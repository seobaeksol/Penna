use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer};

use crate::error::FsError;
use crate::io::{atomic_write, hash_bytes, read_document};

const WATCH_DEBOUNCE_MS: u64 = 200;

/// External filesystem change notification emitted after self-write filtering (`TECH-02` 5.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExternalChangeEvent {
    /// File on disk was modified by an external process (AI agent, Git, another editor).
    Modified {
        /// Watched file path.
        path: PathBuf,
        /// Updated UTF-8 file contents.
        content: String,
        /// `blake3` digest of the updated file.
        hash: [u8; 32],
    },
    /// Watched file was removed or moved away.
    Removed {
        /// Watched file path.
        path: PathBuf,
    },
    /// Non-fatal watcher or read error.
    Error(String),
}

/// Policy deciding how `penna-app` responds to an external file modification (`TECH-02` 5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadPolicy {
    /// Clean buffer: automatically reload while preserving scroll ratio.
    AutoReload,
    /// Dirty buffer: keep user edits intact and display sticky conflict banner.
    ConflictBanner,
}

/// Returns the conflict-handling policy for an external change based on buffer dirtiness.
pub fn decide_reload(is_dirty: bool) -> ReloadPolicy {
    if is_dirty {
        ReloadPolicy::ConflictBanner
    } else {
        ReloadPolicy::AutoReload
    }
}

/// Watches a single Markdown document with `200ms` debouncing and self-write hash suppression.
pub struct DocumentWatcher {
    target_path: PathBuf,
    last_self_write_hash: Arc<Mutex<Option<[u8; 32]>>>,
    rx: mpsc::Receiver<ExternalChangeEvent>,
    _debouncer: Debouncer<RecommendedWatcher>,
}

impl std::fmt::Debug for DocumentWatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentWatcher")
            .field("target_path", &self.target_path)
            .finish_non_exhaustive()
    }
}

impl DocumentWatcher {
    /// Starts watching `target_path` by observing its parent directory (catching atomic renames).
    pub fn watch(target_path: impl AsRef<Path>) -> Result<Self, FsError> {
        let target_path = target_path.as_ref().to_path_buf();
        let parent_dir = target_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| FsError::InvalidPath(target_path.clone()))?
            .to_path_buf();
        let target_name: OsString = target_path
            .file_name()
            .map(ToOwned::to_owned)
            .ok_or_else(|| FsError::InvalidPath(target_path.clone()))?;

        let last_self_write_hash = Arc::new(Mutex::new(None));
        let hash_ref = Arc::clone(&last_self_write_hash);
        let watched_path = target_path.clone();
        let (tx, rx) = mpsc::channel::<ExternalChangeEvent>();

        let mut debouncer = new_debouncer(
            Duration::from_millis(WATCH_DEBOUNCE_MS),
            move |result: DebounceEventResult| {
                handle_debounce_result(result, &watched_path, &target_name, &hash_ref, &tx);
            },
        )
        .map_err(|err| FsError::Watch(err.to_string()))?;

        debouncer
            .watcher()
            .watch(&parent_dir, RecursiveMode::NonRecursive)
            .map_err(|err| FsError::Watch(err.to_string()))?;

        Ok(Self {
            target_path,
            last_self_write_hash,
            rx,
            _debouncer: debouncer,
        })
    }

    /// Records the `blake3` hash of an internal save so the watcher suppresses its own event.
    pub fn record_self_write(&self, hash: [u8; 32]) {
        if let Ok(mut guard) = self.last_self_write_hash.lock() {
            *guard = Some(hash);
        }
    }

    /// Atomically writes `bytes` to `self.target_path` while suppressing the resulting watcher echo.
    pub fn atomic_write_tracked(&self, bytes: &[u8]) -> Result<[u8; 32], FsError> {
        let hash = hash_bytes(bytes);
        self.record_self_write(hash);
        atomic_write(&self.target_path, bytes)
    }

    /// Non-blocking poll for the next external file change event.
    pub fn try_recv(&self) -> Option<ExternalChangeEvent> {
        self.rx.try_recv().ok()
    }

    /// Waits up to `timeout` for the next external file change event.
    pub fn recv_timeout(&self, timeout: Duration) -> Option<ExternalChangeEvent> {
        self.rx.recv_timeout(timeout).ok()
    }
}

fn handle_debounce_result(
    result: DebounceEventResult,
    watched_path: &Path,
    target_name: &OsString,
    last_self_write_hash: &Arc<Mutex<Option<[u8; 32]>>>,
    tx: &mpsc::Sender<ExternalChangeEvent>,
) {
    let matches_target = match result {
        Ok(DebouncedEventBatch::Events(events)) => events
            .iter()
            .any(|ev| ev.path.file_name().is_some_and(|name| name == target_name)),
        Ok(DebouncedEventBatch::Rescan) => true,
        Ok(_) => false,
        Err(err) => {
            let _ = tx.send(ExternalChangeEvent::Error(err.to_string()));
            return;
        }
    };
    if !matches_target {
        return;
    }

    if !watched_path.exists() {
        let _ = tx.send(ExternalChangeEvent::Removed {
            path: watched_path.to_path_buf(),
        });
        return;
    }

    match read_document(watched_path) {
        Ok(snapshot) => {
            let is_self_write = last_self_write_hash
                .lock()
                .is_ok_and(|guard| guard.is_some_and(|h| h == snapshot.hash));
            if is_self_write {
                return;
            }
            let _ = tx.send(ExternalChangeEvent::Modified {
                path: snapshot.path,
                content: snapshot.content,
                hash: snapshot.hash,
            });
        }
        Err(err) => {
            let _ = tx.send(ExternalChangeEvent::Error(err.to_string()));
        }
    }
}

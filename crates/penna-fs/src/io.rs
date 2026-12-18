use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use crate::error::FsError;

/// UTF-8 document contents paired with its `blake3` digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSnapshot {
    /// Path that was read.
    pub path: PathBuf,
    /// Validated UTF-8 file text.
    pub content: String,
    /// 32-byte `blake3` hash of `content`.
    pub hash: [u8; 32],
}

/// Computes the `blake3` 256-bit hash of `bytes`.
pub fn hash_bytes(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}

/// Reads a UTF-8 Markdown document and computes its `blake3` digest.
pub fn read_document(path: &Path) -> Result<DocumentSnapshot, FsError> {
    let bytes = fs::read(path)?;
    let hash = hash_bytes(&bytes);
    let content = String::from_utf8(bytes)?;
    Ok(DocumentSnapshot {
        path: path.to_path_buf(),
        content,
        hash,
    })
}

/// Atomically writes `bytes` to `path` via a same-directory temp file + `sync_all` + `persist`.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<[u8; 32], FsError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;

    let mut tmp = NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;

    Ok(hash_bytes(bytes))
}

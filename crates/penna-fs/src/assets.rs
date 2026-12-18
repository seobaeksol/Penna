use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::FsError;
use crate::io::atomic_write;

/// Result of saving an image asset beside a Markdown document (`PRD-02` `F-02.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedAsset {
    /// Absolute filesystem path where the image was written.
    pub absolute_path: PathBuf,
    /// Relative Markdown path using forward slashes (e.g. `assets/pasted-1700000000.png`).
    pub markdown_rel_path: String,
}

/// Saves pasted or dropped image bytes into `<doc_dir>/<assets_dir>/` with collision safety.
pub fn save_asset_image(
    doc_path: &Path,
    assets_dir: &str,
    ext: &str,
    bytes: &[u8],
) -> Result<SavedAsset, FsError> {
    let doc_dir = doc_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| FsError::InvalidPath(doc_path.to_path_buf()))?;

    let clean_dir = assets_dir.trim().trim_matches(['/', '\\']);
    let clean_dir = if clean_dir.is_empty() {
        "assets"
    } else {
        clean_dir
    };

    let clean_ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let clean_ext = if clean_ext.is_empty() {
        "png"
    } else {
        &clean_ext
    };

    let target_dir = doc_dir.join(clean_dir);
    std::fs::create_dir_all(&target_dir)?;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());

    let mut suffix = 0u32;
    let file_name = loop {
        let candidate = if suffix == 0 {
            format!("pasted-{ts}.{clean_ext}")
        } else {
            format!("pasted-{ts}-{suffix}.{clean_ext}")
        };
        let full = target_dir.join(&candidate);
        if !full.exists() {
            break candidate;
        }
        suffix = suffix.saturating_add(1);
    };

    let absolute_path = target_dir.join(&file_name);
    atomic_write(&absolute_path, bytes)?;

    let rel_prefix = clean_dir.replace('\\', "/");
    let markdown_rel_path = format!("{rel_prefix}/{file_name}");

    Ok(SavedAsset {
        absolute_path,
        markdown_rel_path,
    })
}

#![forbid(unsafe_code)]
//! OS and filesystem infrastructure crate for Penna.
//!
//! Responsible for atomic file writes (`tempfile` + persist), `notify`
//! external file-change watching with `last_self_write_hash` filtering,
//! `./assets/` media storage, and `config.toml` management.
//!
//! Forbidden dependencies: Markdown parsing (`pulldown-cmark`, `comrak`),
//! sibling domain crates (`penna-core`, `penna-editor`, `penna-render`,
//! `penna-app`), and GUI frameworks.

mod assets;
mod config;
mod error;
mod io;
mod watcher;
mod workspace;

pub use assets::{SavedAsset, save_asset_image};
pub use config::{
    AppConfig, DEFAULT_MONO_FONT, DEFAULT_PROSE_FONT, LanguageSetting, ReadableWidth,
    TabScrollbarMode, ThemeSetting, TitlebarStyle,
};
pub use error::FsError;
pub use io::{DocumentSnapshot, atomic_write, hash_bytes, read_document};
pub use watcher::{DocumentWatcher, ExternalChangeEvent, ReloadPolicy, decide_reload};
pub use workspace::{WorkspaceEntry, fuzzy_score, scan_workspace_markdown};

/// Canonical crate identifier used for workspace wiring verification.
pub const CRATE_ID: &str = "penna-fs";

#[cfg(test)]
mod tests {
    use super::CRATE_ID;

    #[test]
    fn crate_id_matches_package_name() {
        assert_eq!(CRATE_ID, "penna-fs");
    }
}

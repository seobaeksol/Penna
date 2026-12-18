use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

use iced::widget::text_editor;
use penna_core::{DocumentIr, parse_document};
use penna_editor::{EditorBuffer, SearchMatch, SearchOptions, find_matches};
use penna_fs::{DocumentWatcher, atomic_write, read_document};

/// Per-tab document state supporting multi-tab editing and Live Hybrid block editing (`PRD-02` `F-02.5`, `F-03.3`).
pub(crate) struct DocumentTab {
    /// Backing file path on disk, if saved/opened from disk.
    pub file_path: Option<PathBuf>,
    /// Core `ropey`-backed editor buffer.
    pub buffer: EditorBuffer,
    /// `iced` text-editor widget backing content for Split Mode.
    pub editor_content: text_editor::Content,
    /// Parsed `DocumentIr` snapshot.
    pub doc: DocumentIr,
    /// File watcher with `last_self_write_hash` suppression.
    pub watcher: Option<DocumentWatcher>,
    /// Active slide index per `Carousel` `BlockNode.id`.
    pub carousel_index: HashMap<u64, usize>,
    /// Pending disk text when external changes occur on a dirty buffer.
    pub conflict_disk_content: Option<String>,
    /// Most recently copied code block ID for `Copied` feedback.
    pub copied_block_id: Option<u64>,
    /// Active search hits within this tab.
    pub search_matches: Vec<SearchMatch>,
    /// Index of the `BlockNode` currently open for inline editing in `AppMode::Live`.
    pub editing_block: Option<usize>,
    /// Inline editor content for `editing_block`.
    pub block_editor_content: text_editor::Content,
    /// Source byte span of `editing_block` in `buffer`.
    pub block_editor_span: Option<Range<usize>>,
}

impl DocumentTab {
    /// Opens a Markdown file from disk, or returns an error string if reading fails.
    pub(crate) fn from_path(path: PathBuf) -> Result<Self, String> {
        let snap = read_document(&path).map_err(|err| err.to_string())?;
        let watcher = DocumentWatcher::watch(&path).ok();
        Ok(Self::from_text(Some(path), &snap.content, watcher))
    }

    /// Creates a `DocumentTab` from raw Markdown text and optional backing path/watcher.
    pub(crate) fn from_text(
        file_path: Option<PathBuf>,
        text: &str,
        watcher: Option<DocumentWatcher>,
    ) -> Self {
        let buffer = EditorBuffer::from_text(text);
        let editor_content = text_editor::Content::with_text(text);
        let doc = parse_document(text);
        Self {
            file_path,
            buffer,
            editor_content,
            doc,
            watcher,
            carousel_index: HashMap::new(),
            conflict_disk_content: None,
            copied_block_id: None,
            search_matches: Vec::new(),
            editing_block: None,
            block_editor_content: text_editor::Content::new(),
            block_editor_span: None,
        }
    }

    /// Short display title for the tab bar and window title.
    pub(crate) fn title(&self) -> String {
        let name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map_or_else(
                || "Untitled.md".to_string(),
                |n| n.to_string_lossy().into_owned(),
            );
        if self.buffer.is_dirty() {
            format!("{name}*")
        } else {
            name
        }
    }

    /// Applies an updated full-document source string to `buffer` and `doc`.
    pub(crate) fn apply_source_change(&mut self, updated: &str) {
        let len = self.buffer.len_bytes();
        self.buffer.replace_range(0..len, updated);
        self.doc = parse_document(updated);
    }

    /// Reloads external disk contents into `buffer`, `editor_content`, and `doc`.
    pub(crate) fn reload(&mut self, content: &str) {
        self.buffer.reset_from_str(content);
        self.editor_content = text_editor::Content::with_text(content);
        self.doc = parse_document(content);
        self.cancel_block_edit();
    }

    /// Refreshes `search_matches` when search is active.
    pub(crate) fn refresh_search_matches(&mut self, active: bool, query: &str) {
        if !active || query.is_empty() {
            self.search_matches.clear();
            return;
        }
        let text = self.buffer.text();
        self.search_matches = find_matches(&text, query, SearchOptions::default());
    }

    /// Begins inline Live Hybrid editing for `block_idx`.
    pub(crate) fn start_block_edit(&mut self, block_idx: usize) {
        let Some(block) = self.doc.blocks.get(block_idx) else {
            return;
        };
        let span = block.source_span.clone();
        let full = self.buffer.text();
        let slice = full.get(span.clone()).unwrap_or_default();
        self.editing_block = Some(block_idx);
        self.block_editor_span = Some(span);
        self.block_editor_content = text_editor::Content::with_text(slice);
    }

    /// Commits the active Live Hybrid block edit back into `buffer`, `editor_content`, and `doc`.
    pub(crate) fn commit_block_edit(&mut self) -> bool {
        let Some(span) = self.block_editor_span.take() else {
            self.editing_block = None;
            return false;
        };
        let replacement = self.block_editor_content.text();
        let trimmed_rep = replacement.trim_end_matches(['\r', '\n']);
        self.buffer.replace_range(span, trimmed_rep);
        let updated = self.buffer.text();
        self.editor_content = text_editor::Content::with_text(&updated);
        self.doc = parse_document(&updated);
        self.editing_block = None;
        true
    }

    /// Cancels the active Live Hybrid block edit without altering `buffer`.
    pub(crate) fn cancel_block_edit(&mut self) {
        self.editing_block = None;
        self.block_editor_span = None;
        self.block_editor_content = text_editor::Content::new();
    }

    /// Saves `buffer` atomically to `file_path` if present.
    pub(crate) fn save_to_disk(&mut self) -> Result<&Path, String> {
        let Some(path) = self.file_path.as_deref() else {
            return Err("No backing file path (scratch buffer)".to_string());
        };
        let bytes = self.buffer.text().into_bytes();
        let write_res = if let Some(watcher) = &self.watcher {
            watcher.atomic_write_tracked(&bytes)
        } else {
            atomic_write(path, &bytes)
        };
        match write_res {
            Ok(_) => {
                self.buffer.mark_clean();
                Ok(path)
            }
            Err(err) => Err(format!("Save failed: {err}")),
        }
    }

    /// Saves `buffer` atomically to a new `path` and binds the tab to that file.
    pub(crate) fn save_as(&mut self, path: PathBuf) -> Result<&Path, String> {
        let bytes = self.buffer.text().into_bytes();
        atomic_write(&path, &bytes).map_err(|err| format!("Save failed: {err}"))?;
        self.watcher = DocumentWatcher::watch(&path).ok();
        self.file_path = Some(path);
        self.buffer.mark_clean();
        self.file_path
            .as_deref()
            .ok_or_else(|| "Missing saved path".to_string())
    }
}

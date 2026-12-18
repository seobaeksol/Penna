#![forbid(unsafe_code)]
//! Text buffer and editing engine for Penna.
//!
//! Responsible for `ropey`-backed text storage, selections and multi-cursor
//! primitives, Undo/Redo transactions, smart list/quote continuation,
//! slash-command text insertion, and line-to-byte-offset conversions.
//!
//! Forbidden dependencies: GUI event loops and UI frameworks
//! (`gpui`, `iced`, `egui`, `slint`, `winit`), rendering, and filesystem layers.

mod buffer;
mod commands;
mod history;
mod search;
mod sync;
mod table;

pub use buffer::{EditorBuffer, EditorError, ImeState, Selection};
pub use commands::{
    SlashCommand, indent_lines, outdent_lines, should_trigger_slash_menu, smart_enter,
    toggle_inline_wrap,
};
pub use search::{SearchMatch, SearchOptions, find_matches, replace_all_in_buffer};
pub use sync::{
    ScrollSource, SyncGuard, editor_line_to_preview_target, preview_block_to_editor_line,
};
pub use table::{add_table_column, add_table_row, format_markdown_table};

/// Canonical crate identifier used for workspace wiring verification.
pub const CRATE_ID: &str = "penna-editor";

/// Returns the wired `penna-core` identifier.
pub fn core_dependency_id() -> &'static str {
    penna_core::CRATE_ID
}

#[cfg(test)]
mod tests {
    use super::{CRATE_ID, core_dependency_id};

    #[test]
    fn crate_wiring_is_valid() {
        assert_eq!(CRATE_ID, "penna-editor");
        assert_eq!(core_dependency_id(), "penna-core");
    }
}

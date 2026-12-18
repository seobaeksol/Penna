#![forbid(unsafe_code)]
//! Core Markdown domain crate for Penna.
//!
//! Responsible for `DocumentIr` construction, `pulldown-cmark` parsing,
//! GitHub Alerts / Carousel / Frontmatter promotion, TOC extraction,
//! and surgical byte-span (`Range<usize>`) edits.
//!
//! Forbidden dependencies: file I/O (`std::fs`, `notify`, `tempfile`),
//! OS dialogs (`rfd`), and GUI frameworks (`gpui`, `iced`, `egui`, `slint`, `winit`).

mod error;
mod frontmatter;
mod ir;
mod math;
mod parser;
mod slug;
mod surgical;

pub use error::CoreError;
pub use ir::{
    AlertKind, BlockKind, BlockNode, CarouselSlide, ColumnAlign, DocumentIr, FootnoteDef,
    Frontmatter, InlineNode, ListItem, TocItem, plain_text,
};
pub use parser::{find_block_for_byte, parse_document};
pub use surgical::{SurgicalEdit, toggle_checkbox_edit, toggle_checkbox_in_place};

/// Canonical crate identifier used for workspace wiring verification.
pub const CRATE_ID: &str = "penna-core";

#[cfg(test)]
mod tests {
    use super::CRATE_ID;

    #[test]
    fn crate_id_matches_package_name() {
        assert_eq!(CRATE_ID, "penna-core");
    }
}

#![forbid(unsafe_code)]
//! Pure-Rust rich rendering pipeline for Penna.
//!
//! Responsible for `syntect` syntax highlighting, Mermaid/LaTeX-to-SVG
//! generation and `tiny-skia` rasterization, image decoding, async worker
//! pool dispatch, and the `128MB` LRU raster asset cache.
//!
//! Forbidden dependencies: UI frameworks (`gpui`, `iced`, `egui`, `slint`, `winit`),
//! editor, and app shell crates. Must return pure RGBA buffers or style spans,
//! never UI framework widget types.

mod cache;
mod export_html;
mod export_pdf;
mod highlight;
mod image_decode;
mod math;
mod mermaid;
mod pool;
mod svg;
mod types;

pub use cache::{CacheStats, DEFAULT_CACHE_BUDGET_BYTES, RenderCache};
pub use export_html::export_html;
pub use export_pdf::export_pdf;
pub use highlight::{SyntaxHighlighter, SyntectHighlighter};
pub use image_decode::decode_image_bytes;
pub use math::{MathRenderSpec, MathRenderer};
pub use mermaid::{mermaid_theme, render_mermaid_rgba, render_mermaid_svg};
pub use pool::{RenderEvent, RenderRequest, RenderWorkerPool};
pub use svg::SvgRasterizer;
pub use types::{
    AssetKind, HighlightedLine, RenderAssetKey, RenderError, RenderOutcome, RgbaColor, RgbaImage,
    StyledSpan, ThemeMode, content_hash,
};

/// Canonical crate identifier used for workspace wiring verification.
pub const CRATE_ID: &str = "penna-render";

/// Returns the wired `penna-core` identifier.
pub fn core_dependency_id() -> &'static str {
    penna_core::CRATE_ID
}

#[cfg(test)]
mod tests {
    use super::{CRATE_ID, core_dependency_id};

    #[test]
    fn crate_wiring_is_valid() {
        assert_eq!(CRATE_ID, "penna-render");
        assert_eq!(core_dependency_id(), "penna-core");
    }
}

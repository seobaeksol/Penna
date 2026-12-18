use std::sync::Arc;

use thiserror::Error;

/// Active visual theme variant (`PRD-03`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    /// Light theme (`#FFFFFF` canvas, `#1F2328` text).
    Light,
    /// Dark theme (`#111317` canvas, `#E6EDF3` text).
    Dark,
}

/// Kind of asynchronously rasterized visual asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    /// Mermaid diagram rendered via pure-Rust SVG + `resvg`.
    Mermaid,
    /// Display LaTeX math block.
    MathBlock,
    /// Inline LaTeX math span.
    MathInline,
    /// Local raster or SVG image asset.
    LocalImage,
}

/// Immutable cache key for rasterized textures (`TECH-02` Section 3).
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct RenderAssetKey {
    /// Asset category.
    pub kind: AssetKind,
    /// 64-bit `blake3` prefix hash of raw source or file bytes+metadata.
    pub content_hash: u64,
    /// Theme palette variant.
    pub theme_variant: ThemeMode,
    /// `HiDPI` scale factor multiplied by 100 (e.g. `150` = `1.5x`).
    pub scale_x100: u16,
    /// Maximum layout width in logical pixels.
    pub max_width_px: u32,
}

/// Pure straight-RGBA8 bitmap buffer returned to UI shells (never a GUI widget type).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    /// Bitmap width in pixels.
    pub width: u32,
    /// Bitmap height in pixels.
    pub height: u32,
    /// Unpremultiplied RGBA8 pixels (`width * height * 4` bytes).
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    /// Returns total pixel buffer size in bytes.
    pub fn byte_len(&self) -> usize {
        self.pixels.len()
    }
}

/// 8-bit RGBA color value for syntax-highlighted spans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbaColor {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel.
    pub a: u8,
}

/// Single syntax-highlighted span within a line of code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyledSpan {
    /// Slice text.
    pub text: String,
    /// Foreground color.
    pub fg: RgbaColor,
    /// Bold font weight flag.
    pub bold: bool,
    /// Italic font style flag.
    pub italic: bool,
}

/// Highlighted code line composed of styled spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightedLine {
    /// Styled spans covering the line.
    pub spans: Vec<StyledSpan>,
}

/// Result delivered by the background render worker pool.
#[derive(Debug, Clone)]
pub enum RenderOutcome {
    /// Rasterization succeeded with a shared RGBA buffer.
    Ready(Arc<RgbaImage>),
    /// Rendering failed gracefully; UI should display raw source + error badge (`PRD-02`).
    Fallback {
        /// Human-readable error summary.
        reason: String,
        /// Original source text for fallback display.
        raw_source: String,
    },
}

/// Errors produced by `penna-render` pipelines.
#[derive(Debug, Clone, Error)]
pub enum RenderError {
    /// Mermaid parsing or layout failed.
    #[error("mermaid render failed: {0}")]
    Mermaid(String),

    /// LaTeX parsing or typesetting failed.
    #[error("latex render failed: {0}")]
    Latex(String),

    /// SVG parsing or `tiny-skia` rasterization failed.
    #[error("svg rasterization failed: {0}")]
    Svg(String),

    /// Image decoding or resizing failed.
    #[error("image decode failed: {0}")]
    ImageDecode(String),
}

/// Computes a stable 64-bit `blake3` prefix hash for asset keying.
pub fn content_hash(bytes: &[u8]) -> u64 {
    let digest = blake3::hash(bytes);
    let first8: [u8; 8] = [
        digest.as_bytes()[0],
        digest.as_bytes()[1],
        digest.as_bytes()[2],
        digest.as_bytes()[3],
        digest.as_bytes()[4],
        digest.as_bytes()[5],
        digest.as_bytes()[6],
        digest.as_bytes()[7],
    ];
    u64::from_le_bytes(first8)
}

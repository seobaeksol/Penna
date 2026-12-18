use std::sync::OnceLock;

use latex_rust::{Color, Dim, MathFont, SvgOptions, latex_to_svg};

use crate::svg::SvgRasterizer;
use crate::types::{RenderError, RgbaImage, ThemeMode};

/// Parameters controlling LaTeX math SVG/RGBA rendering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MathRenderSpec {
    /// `true` for display block style, `false` for inline style.
    pub display: bool,
    /// Active visual theme variant.
    pub theme: ThemeMode,
    /// Base font size in points.
    pub font_size_pt: i64,
    /// `HiDPI` scale factor.
    pub scale_factor: f32,
    /// Maximum layout width in logical pixels.
    pub max_width_px: u32,
}

/// Pure-Rust LaTeX math renderer backed by `latex-rust` and embedded STIX Two Math font.
#[derive(Default)]
pub struct MathRenderer {
    font: OnceLock<Result<MathFont, String>>,
}

impl std::fmt::Debug for MathRenderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MathRenderer").finish_non_exhaustive()
    }
}

impl MathRenderer {
    /// Creates a lazily initialized LaTeX math renderer.
    pub fn new() -> Self {
        Self::default()
    }

    fn font(&self) -> Result<&MathFont, RenderError> {
        let res = self.font.get_or_init(|| {
            MathFont::stix_two_math().map_err(|err| format!("failed to load STIX Two Math: {err}"))
        });
        match res {
            Ok(font) => Ok(font),
            Err(msg) => Err(RenderError::Latex(msg.clone())),
        }
    }

    /// Renders a LaTeX math expression into a self-contained SVG string (`PRD-02` `F-01.4`).
    pub fn render_latex_svg(
        &self,
        latex: &str,
        display: bool,
        theme: ThemeMode,
        font_size_pt: i64,
    ) -> Result<String, RenderError> {
        let trimmed = latex.trim();
        if trimmed.is_empty() {
            return Err(RenderError::Latex("empty math expression".to_string()));
        }

        let font = self.font()?;
        let mut options = SvgOptions::new();
        options.font_size_pt = Dim::from_i64(font_size_pt.clamp(8, 72));
        options.display = display;
        options.color = match theme {
            ThemeMode::Light => Color::rgb(0x1F, 0x23, 0x28),
            ThemeMode::Dark => Color::rgb(0xE6, 0xED, 0xF3),
        };

        let latex_owned = trimmed.to_string();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            latex_to_svg(&latex_owned, font, &options)
        }));

        match outcome {
            Ok(Ok(svg)) => Ok(svg),
            Ok(Err(err)) => Err(RenderError::Latex(err.to_string())),
            Err(_) => Err(RenderError::Latex(
                "latex renderer panicked on input".to_string(),
            )),
        }
    }

    /// Renders a LaTeX math expression directly to an unpremultiplied RGBA8 bitmap.
    pub fn render_latex_rgba(
        &self,
        rasterizer: &SvgRasterizer,
        latex: &str,
        spec: MathRenderSpec,
    ) -> Result<RgbaImage, RenderError> {
        let svg = self.render_latex_svg(latex, spec.display, spec.theme, spec.font_size_pt)?;
        rasterizer.rasterize_svg(&svg, spec.scale_factor, spec.max_width_px)
    }
}

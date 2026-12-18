use std::sync::Arc;

use tiny_skia::{Pixmap, Transform};
use usvg::{FontdbResolver, Resolvers};

use crate::types::{RenderError, RgbaImage};

/// Pure-Rust SVG parser and `tiny-skia` rasterizer caching system fonts once.
#[derive(Clone)]
pub struct SvgRasterizer {
    font_resolver: Arc<FontdbResolver>,
}

impl std::fmt::Debug for SvgRasterizer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SvgRasterizer").finish_non_exhaustive()
    }
}

impl Default for SvgRasterizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SvgRasterizer {
    /// Initializes an SVG rasterizer with lazy-cached OS system fonts (DirectWrite on Windows).
    pub fn new() -> Self {
        Self {
            font_resolver: Arc::new(FontdbResolver::system()),
        }
    }

    /// Rasterizes an SVG XML string into an unpremultiplied RGBA8 bitmap clamped to `max_width_px`.
    pub fn rasterize_svg(
        &self,
        svg: &str,
        scale_factor: f32,
        max_width_px: u32,
    ) -> Result<RgbaImage, RenderError> {
        let options = usvg::Options {
            font_family: "Malgun Gothic".to_string(),
            ..usvg::Options::default()
        };
        let resolvers = Resolvers {
            font: self.font_resolver.as_ref(),
            ..Resolvers::default()
        };

        let tree = usvg::Tree::from_str(svg, &options, &resolvers)
            .map_err(|err| RenderError::Svg(format!("usvg parse error: {err}")))?;

        let size = tree.size();
        let src_w = size.width().max(1.0);
        let src_h = size.height().max(1.0);

        let safe_scale = scale_factor.clamp(0.5, 4.0);
        let max_target_w = (max_width_px.max(64) as f32) * safe_scale;

        let desired_w = src_w * safe_scale;
        let effective_scale = if desired_w > max_target_w {
            safe_scale * (max_target_w / desired_w)
        } else {
            safe_scale
        };

        let out_w = ((src_w * effective_scale).ceil() as u32).clamp(1, 8192);
        let out_h = ((src_h * effective_scale).ceil() as u32).clamp(1, 8192);

        let mut pixmap = Pixmap::new(out_w, out_h).ok_or_else(|| {
            RenderError::Svg(format!("failed to allocate {out_w}x{out_h} pixmap"))
        })?;

        let transform = Transform::from_scale(effective_scale, effective_scale);
        resvg::render(&tree, transform, &mut pixmap.as_mut());

        let pixels = unpremultiply_rgba(pixmap.take());
        Ok(RgbaImage {
            width: out_w,
            height: out_h,
            pixels,
        })
    }
}

/// Converts `tiny-skia` premultiplied RGBA bytes to standard straight RGBA8.
fn unpremultiply_rgba(mut premul: Vec<u8>) -> Vec<u8> {
    for chunk in premul.as_chunks_mut::<4>().0 {
        let a = chunk[3];
        if a > 0 && a < 255 {
            let alpha = u16::from(a);
            chunk[0] = ((u16::from(chunk[0]) * 255) / alpha).min(255) as u8;
            chunk[1] = ((u16::from(chunk[1]) * 255) / alpha).min(255) as u8;
            chunk[2] = ((u16::from(chunk[2]) * 255) / alpha).min(255) as u8;
        }
    }
    premul
}

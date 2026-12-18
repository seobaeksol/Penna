use std::io::Cursor;

use image::ImageReader;
use image::imageops::FilterType;

use crate::svg::SvgRasterizer;
use crate::types::{RenderError, RgbaImage};

/// Decodes a local raster (`PNG`/`JPEG`/`WEBP`/`GIF`) or `SVG` image into RGBA8.
///
/// When `full_resolution` is `false`, downsamples wide images to `max_width_px * scale_factor`
/// on the worker thread (`TECH-02` Section 6.3); `full_resolution = true` serves lightbox zoom.
pub fn decode_image_bytes(
    bytes: &[u8],
    is_svg: bool,
    rasterizer: &SvgRasterizer,
    max_width_px: u32,
    scale_factor: f32,
    full_resolution: bool,
) -> Result<RgbaImage, RenderError> {
    if is_svg {
        let svg = std::str::from_utf8(bytes)
            .map_err(|err| RenderError::Svg(format!("invalid UTF-8 SVG: {err}")))?;
        let target_max_w = if full_resolution { 4096 } else { max_width_px };
        return rasterizer.rasterize_svg(svg, scale_factor, target_max_w);
    }

    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|err| RenderError::ImageDecode(err.to_string()))?;

    let mut img = reader
        .decode()
        .map_err(|err| RenderError::ImageDecode(err.to_string()))?;

    if !full_resolution {
        let target_max_w = ((max_width_px.max(64) as f32) * scale_factor.clamp(0.5, 4.0))
            .round()
            .clamp(64.0, 4096.0) as u32;
        if img.width() > target_max_w {
            let new_h = ((u64::from(img.height()) * u64::from(target_max_w))
                / u64::from(img.width()).max(1))
            .max(1) as u32;
            img = img.resize_exact(target_max_w, new_h, FilterType::Triangle);
        }
    }

    let rgba = img.to_rgba8();
    let width = rgba.width();
    let height = rgba.height();
    Ok(RgbaImage {
        width,
        height,
        pixels: rgba.into_raw(),
    })
}

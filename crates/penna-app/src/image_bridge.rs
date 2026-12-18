use iced::widget::image::Handle;
use penna_render::RgbaImage;

/// Converts a pure-Rust straight RGBA8 buffer from `penna-render` into an `iced` image `Handle`.
pub(crate) fn rgba_to_iced_handle(img: &RgbaImage) -> Option<Handle> {
    if img.width == 0 || img.height == 0 {
        return None;
    }
    let expected = usize::try_from(img.width)
        .ok()?
        .checked_mul(usize::try_from(img.height).ok()?)?
        .checked_mul(4)?;
    if img.pixels.len() != expected {
        return None;
    }
    Some(Handle::from_rgba(img.width, img.height, img.pixels.clone()))
}

#[cfg(test)]
mod tests {
    use penna_render::RgbaImage;

    use super::rgba_to_iced_handle;

    #[test]
    fn converts_valid_rgba_and_rejects_empty_dimensions() {
        let empty = RgbaImage {
            width: 0,
            height: 1,
            pixels: Vec::new(),
        };
        assert!(rgba_to_iced_handle(&empty).is_none());

        let valid = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![0xFF, 0x00, 0x00, 0xFF, 0x00, 0xFF, 0x00, 0xFF],
        };
        assert!(rgba_to_iced_handle(&valid).is_some());
    }
}

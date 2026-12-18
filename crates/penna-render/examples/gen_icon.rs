//! Generates `assets/icons/penna.ico` (16/32/48/256px PNG-in-ICO) from `assets/icons/penna.svg`.

use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let svg_bytes = fs::read("assets/icons/penna.svg")?;
    let opt = usvg::Options::default();
    let resolvers = usvg::Resolvers::default();
    let tree = usvg::Tree::from_data(&svg_bytes, &opt, &resolvers)?;

    let sizes: [u32; 4] = [16, 32, 48, 256];
    let mut images: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());

    for size in sizes {
        let mut pixmap =
            tiny_skia::Pixmap::new(size, size).ok_or("failed to allocate icon pixmap")?;
        let sx = size as f32 / tree.size().width();
        let sy = size as f32 / tree.size().height();
        let transform = tiny_skia::Transform::from_scale(sx, sy);
        resvg::render(&tree, transform, &mut pixmap.as_mut());
        let png = pixmap.encode_png()?;
        if size == 256 {
            fs::create_dir_all("target")?;
            fs::write("target/icon-256.png", &png)?;
        }
        images.push((size, png));
    }

    let ico = pack_png_ico(&images)?;
    fs::write(Path::new("assets/icons/penna.ico"), ico)?;
    println!("Generated assets/icons/penna.ico and target/icon-256.png");
    Ok(())
}

fn pack_png_ico(images: &[(u32, Vec<u8>)]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let count = u16::try_from(images.len())?;
    let mut out = Vec::new();
    // ICONDIR header: reserved=0, type=1 (icon), count
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + u32::from(count) * 16;
    for (size, png) in images {
        let dim = if *size >= 256 {
            0u8
        } else {
            u8::try_from(*size)?
        };
        let len = u32::try_from(png.len())?;
        out.push(dim); // width
        out.push(dim); // height
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset = offset.checked_add(len).ok_or("icon size overflow")?;
    }

    for (_, png) in images {
        out.extend_from_slice(png);
    }
    Ok(out)
}

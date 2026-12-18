use std::sync::Arc;
use std::time::{Duration, Instant};

use penna_render::{
    AssetKind, MathRenderSpec, MathRenderer, RenderAssetKey, RenderCache, RenderOutcome,
    RenderRequest, RenderWorkerPool, RgbaImage, SvgRasterizer, SyntaxHighlighter,
    SyntectHighlighter, ThemeMode, content_hash, render_mermaid_rgba,
};

fn has_non_uniform_pixels(img: &RgbaImage) -> bool {
    let mut first: Option<&[u8]> = None;
    for px in img.pixels.as_chunks::<4>().0 {
        if let Some(f) = first {
            if px != f {
                return true;
            }
        } else {
            first = Some(px);
        }
    }
    false
}

#[test]
fn syntect_highlights_rust_toml_and_unknown_language() {
    let hl = SyntectHighlighter::new();

    let rust_lines = hl.highlight(
        Some("rust"),
        "pub fn hello() {\n    println!(\"hi\");\n}\n",
        ThemeMode::Dark,
    );
    assert_eq!(rust_lines.len(), 3);
    assert_ne!(rust_lines[0].spans, Vec::new());

    let toml_lines = hl.highlight(
        Some("toml"),
        "[package]\nname = \"penna\"\n",
        ThemeMode::Light,
    );
    assert_eq!(toml_lines.len(), 2);

    let unknown_lines = hl.highlight(Some("nonexistent-lang-xyz"), "plain text", ThemeMode::Light);
    assert_eq!(unknown_lines.len(), 1);
    assert_eq!(unknown_lines[0].spans[0].text, "plain text");
}

#[test]
fn spike_b_mermaid_renders_light_dark_and_handles_invalid_input() -> Result<(), String> {
    let rasterizer = SvgRasterizer::new();

    let diagrams = [
        "flowchart LR\n    File[\"Markdown File\"] --> Parser[\"penna-core IR\"]\n    Parser --> Render[\"penna-render SVG\"]",
        "sequenceDiagram\n    participant U as 사용자\n    participant E as penna-editor\n    U->>E: 한글 입력 (가나다)\n    E-->>U: 즉시 반영",
        "stateDiagram-v2\n    [*] --> ReaderMode\n    ReaderMode --> SplitMode : Ctrl+E",
    ];

    for src in diagrams {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let img = render_mermaid_rgba(&rasterizer, src, mode, 1.5, 780)
                .map_err(|err| format!("mermaid failed in {mode:?}: {err}"))?;
            assert!(img.width > 10 && img.height > 10);
            assert_eq!(
                img.pixels.len(),
                usize::try_from(img.width * img.height * 4).map_err(|e| e.to_string())?
            );
            assert!(has_non_uniform_pixels(&img), "mermaid output was blank");
        }
    }

    let invalid = render_mermaid_rgba(
        &rasterizer,
        "not_a_mermaid_diagram ???\n   %%% invalid",
        ThemeMode::Light,
        1.0,
        780,
    );
    assert!(invalid.is_err(), "invalid mermaid header should return Err");

    let invalid_flowchart = render_mermaid_rgba(
        &rasterizer,
        "flowchart INVALID_SYNTAX\n    A ---> ??? ---> B",
        ThemeMode::Dark,
        1.5,
        780,
    );
    assert!(
        invalid_flowchart.is_err(),
        "flowchart with invalid direction should return Err"
    );

    Ok(())
}

#[test]
fn spike_b_latex_renders_formulas_and_handles_malformed_input() -> Result<(), String> {
    let rasterizer = SvgRasterizer::new();
    let math = MathRenderer::new();

    let inline_img = math
        .render_latex_rgba(
            &rasterizer,
            r"E = mc^2",
            MathRenderSpec {
                display: false,
                theme: ThemeMode::Light,
                font_size_pt: 14,
                scale_factor: 1.5,
                max_width_px: 780,
            },
        )
        .map_err(|err| format!("inline math failed: {err}"))?;
    assert!(inline_img.width > 5 && inline_img.height > 5);
    assert!(has_non_uniform_pixels(&inline_img));

    let quadratic = math
        .render_latex_rgba(
            &rasterizer,
            r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
            MathRenderSpec {
                display: true,
                theme: ThemeMode::Dark,
                font_size_pt: 18,
                scale_factor: 2.0,
                max_width_px: 780,
            },
        )
        .map_err(|err| format!("quadratic block math failed: {err}"))?;
    assert!(quadratic.width > 20 && quadratic.height > 10);
    assert!(has_non_uniform_pixels(&quadratic));

    let integral = math
        .render_latex_rgba(
            &rasterizer,
            r"\int_{0}^{\infty} e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}",
            MathRenderSpec {
                display: true,
                theme: ThemeMode::Light,
                font_size_pt: 18,
                scale_factor: 1.5,
                max_width_px: 780,
            },
        )
        .map_err(|err| format!("integral block math failed: {err}"))?;
    assert!(integral.width > 20 && integral.height > 10);
    assert!(has_non_uniform_pixels(&integral));

    let invalid = math.render_latex_rgba(
        &rasterizer,
        r"\frac{1}{",
        MathRenderSpec {
            display: true,
            theme: ThemeMode::Light,
            font_size_pt: 16,
            scale_factor: 1.0,
            max_width_px: 780,
        },
    );
    assert!(invalid.is_err(), "malformed latex should degrade to Err");

    Ok(())
}

#[test]
fn lru_cache_evicts_by_byte_budget_and_hits_under_2ms() {
    let mut cache = RenderCache::new(100);
    let make_key = |id: u64| RenderAssetKey {
        kind: AssetKind::MathBlock,
        content_hash: id,
        theme_variant: ThemeMode::Light,
        scale_x100: 100,
        max_width_px: 780,
    };
    let make_img = |bytes: usize| {
        Arc::new(RgbaImage {
            width: 1,
            height: (bytes / 4) as u32,
            pixels: vec![0xAA; bytes],
        })
    };

    cache.insert(make_key(1), make_img(40));
    cache.insert(make_key(2), make_img(40));
    assert_eq!(cache.current_bytes(), 80);

    // Touch key 1 so key 2 becomes LRU
    assert!(cache.get(&make_key(1)).is_some());

    cache.insert(make_key(3), make_img(40));
    assert!(cache.current_bytes() <= 100);
    assert!(
        cache.get(&make_key(2)).is_none(),
        "LRU entry 2 should be evicted"
    );
    assert!(cache.get(&make_key(1)).is_some());
    assert!(cache.get(&make_key(3)).is_some());

    let start = Instant::now();
    let _hit = cache.get(&make_key(3));
    assert!(start.elapsed() < Duration::from_millis(2));
}

#[test]
fn worker_pool_renders_async_and_caches_subsequent_hits() -> Result<(), String> {
    let pool = RenderWorkerPool::new(2, 4 * 1024 * 1024);
    let src = "flowchart LR\n    A --> B";
    let key = RenderAssetKey {
        kind: AssetKind::Mermaid,
        content_hash: content_hash(src.as_bytes()),
        theme_variant: ThemeMode::Light,
        scale_x100: 100,
        max_width_px: 780,
    };

    assert!(
        pool.submit(
            key,
            RenderRequest::Mermaid {
                source: src.to_string()
            }
        )
        .is_none()
    );

    let event = pool
        .recv_timeout(Duration::from_secs(10))
        .ok_or_else(|| "worker pool timed out waiting for AssetReady".to_string())?;
    assert_eq!(event.key, key);
    assert!(matches!(event.outcome, RenderOutcome::Ready(_)));

    let start = Instant::now();
    let cached = pool.get_cached(&key);
    assert!(cached.is_some());
    assert!(start.elapsed() < Duration::from_millis(2));

    Ok(())
}

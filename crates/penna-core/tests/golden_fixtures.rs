use std::fs;
use std::path::{Path, PathBuf};

use penna_core::{
    AlertKind, BlockKind, BlockNode, ColumnAlign, InlineNode, parse_document, plain_text,
    toggle_checkbox_in_place,
};

fn repo_root() -> Result<PathBuf, String> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            format!(
                "failed to resolve repository root from {}",
                manifest_dir.display()
            )
        })
}

fn read_fixture(rel_path: &str) -> Result<String, String> {
    let full_path = repo_root()?.join(rel_path);
    let content = fs::read_to_string(&full_path)
        .map_err(|err| format!("failed to read fixture {}: {err}", full_path.display()))?;
    assert!(
        !content.trim().is_empty(),
        "fixture {rel_path} must not be empty"
    );
    Ok(content)
}

fn collect_inlines<'a>(blocks: &'a [BlockNode], out: &mut Vec<&'a InlineNode>) {
    for block in blocks {
        match &block.kind {
            BlockKind::Heading { inlines, .. } | BlockKind::Paragraph(inlines) => {
                out.extend(inlines.iter());
            }
            BlockKind::Alert { blocks: inner, .. } | BlockKind::BlockQuote(inner) => {
                collect_inlines(inner, out);
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    collect_inlines(&item.blocks, out);
                }
            }
            BlockKind::Table { headers, rows, .. } => {
                for cell in headers {
                    out.extend(cell.iter());
                }
                for row in rows {
                    for cell in row {
                        out.extend(cell.iter());
                    }
                }
            }
            _ => {}
        }
    }
}

#[test]
fn all_living_spec_fixtures_parse_cleanly() -> Result<(), String> {
    let spec_docs = [
        "README.md",
        "docs/prd/01-product-overview.md",
        "docs/prd/02-functional-spec.md",
        "docs/prd/03-ux-and-design-spec.md",
        "docs/tech/01-tech-stack-evaluation.md",
        "docs/tech/02-system-architecture.md",
        "docs/tech/03-implementation-roadmap.md",
    ];

    for rel_path in spec_docs {
        let content = read_fixture(rel_path)?;
        let ir = parse_document(&content);
        assert!(
            !ir.blocks.is_empty(),
            "parsed blocks should not be empty for {rel_path}"
        );
        assert!(
            !ir.toc.is_empty(),
            "parsed TOC should not be empty for {rel_path}"
        );
    }
    Ok(())
}

#[test]
fn kitchen_sink_fixture_parses_all_rich_constructs() -> Result<(), String> {
    let content = read_fixture("tests/fixtures/kitchen-sink.md")?;
    let ir = parse_document(&content);

    let fm = ir
        .frontmatter
        .as_ref()
        .ok_or_else(|| "missing frontmatter in kitchen-sink.md".to_string())?;
    assert!(
        fm.entries
            .iter()
            .any(|(k, v)| k == "title" && v.contains("Kitchen Sink"))
    );

    let heading_levels: Vec<u8> = ir
        .blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::Heading { level, .. } => Some(*level),
            _ => None,
        })
        .collect();
    for lvl in 1..=6 {
        assert!(heading_levels.contains(&lvl), "missing heading H{lvl}");
    }

    let alerts: Vec<AlertKind> = ir
        .blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::Alert { kind, .. } => Some(*kind),
            _ => None,
        })
        .collect();
    assert_eq!(alerts.len(), 6, "expected 5 alert kinds + lowercase note");
    assert!(alerts.contains(&AlertKind::Note));
    assert!(alerts.contains(&AlertKind::Tip));
    assert!(alerts.contains(&AlertKind::Important));
    assert!(alerts.contains(&AlertKind::Warning));
    assert!(alerts.contains(&AlertKind::Caution));

    let table = ir.blocks.iter().find_map(|b| match &b.kind {
        BlockKind::Table {
            alignments,
            headers,
            rows,
        } => Some((alignments, headers, rows)),
        _ => None,
    });
    let (alignments, headers, rows) =
        table.ok_or_else(|| "missing table in kitchen-sink.md".to_string())?;
    assert_eq!(
        alignments,
        &[ColumnAlign::Left, ColumnAlign::Center, ColumnAlign::Right]
    );
    assert_eq!(headers.len(), 3);
    assert_eq!(rows.len(), 3);

    let code_langs: Vec<Option<&str>> = ir
        .blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::CodeBlock { language, .. } => Some(language.as_deref()),
            _ => None,
        })
        .collect();
    assert!(code_langs.contains(&Some("rust")));
    assert!(code_langs.contains(&Some("toml")));
    assert!(code_langs.contains(&Some("powershell")));

    let mermaid_count = ir
        .blocks
        .iter()
        .filter(|b| matches!(b.kind, BlockKind::MermaidBlock { .. }))
        .count();
    assert_eq!(mermaid_count, 4, "expected 4 mermaid blocks");

    let math_blocks: Vec<&str> = ir
        .blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::MathBlock { latex } => Some(latex.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(math_blocks.len(), 2, "expected $$ and \\[ math blocks");
    assert!(math_blocks[0].contains("\\frac"));
    assert!(math_blocks[1].contains("\\int"));

    let mut all_inlines = Vec::new();
    collect_inlines(&ir.blocks, &mut all_inlines);
    let inline_maths: Vec<&str> = all_inlines
        .iter()
        .filter_map(|n| match n {
            InlineNode::MathInline(m) => Some(m.as_str()),
            _ => None,
        })
        .collect();
    assert!(inline_maths.contains(&"E = mc^2"));
    assert!(inline_maths.contains(&"a^2 + b^2 = c^2"));
    assert!(
        !inline_maths
            .iter()
            .any(|m| m.contains("100") || m.contains("200"))
    );

    let slides = ir
        .blocks
        .iter()
        .find_map(|b| match &b.kind {
            BlockKind::Carousel { slides } => Some(slides),
            _ => None,
        })
        .ok_or_else(|| "missing carousel block in kitchen-sink.md".to_string())?;
    assert_eq!(slides.len(), 3);

    assert!(ir.footnotes.iter().any(|f| f.label == "1"));

    // Verify plain_text helper extracts non-empty headings
    if let BlockKind::Heading { inlines, .. } = &ir.blocks[0].kind {
        assert!(plain_text(inlines).contains("Penna Kitchen Sink"));
    }

    Ok(())
}

#[test]
fn kitchen_sink_surgical_checkbox_toggle() -> Result<(), String> {
    let content = read_fixture("tests/fixtures/kitchen-sink.md")?;
    let ir = parse_document(&content);

    let mut checkbox_spans = Vec::new();
    for b in &ir.blocks {
        if let BlockKind::List { items, .. } = &b.kind {
            for item in items {
                if let Some(span) = &item.checkbox_span {
                    checkbox_spans.push((item.checked, span.clone()));
                }
            }
        }
    }
    assert_ne!(checkbox_spans, Vec::new());
    let (was_checked, first_span) = &checkbox_spans[0];
    assert_eq!(*was_checked, Some(false));
    let mut edited = content.clone();
    let toggled = toggle_checkbox_in_place(&mut edited, first_span.clone())
        .map_err(|err| format!("surgical checkbox toggle failed: {err}"))?;
    assert!(toggled);
    assert_eq!(edited.len(), content.len());
    assert_eq!(&edited[first_span.clone()], "[x]");
    Ok(())
}

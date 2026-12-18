use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use penna_core::{
    AlertKind, BlockKind, BlockNode, ColumnAlign, DocumentIr, Frontmatter, InlineNode, ListItem,
};

use crate::highlight::{SyntaxHighlighter, SyntectHighlighter};
use crate::math::MathRenderer;
use crate::mermaid::render_mermaid_svg;
use crate::types::ThemeMode;

struct ExportCtx<'a> {
    theme: ThemeMode,
    base_dir: Option<&'a Path>,
    highlighter: SyntectHighlighter,
    math: MathRenderer,
    carousel_seq: usize,
}

/// Exports a parsed `DocumentIr` as a self-contained single-file HTML5 document (`PRD-02` `F-04.2`).
pub fn export_html(
    doc: &DocumentIr,
    theme: ThemeMode,
    title: &str,
    base_dir: Option<&Path>,
) -> String {
    let mut ctx = ExportCtx {
        theme,
        base_dir,
        highlighter: SyntectHighlighter::new(),
        math: MathRenderer::new(),
        carousel_seq: 0,
    };

    let mut body = String::new();
    if let Some(fm) = &doc.frontmatter {
        append_frontmatter_html(fm, &mut body);
    }
    for block in &doc.blocks {
        append_block_html(block, &mut ctx, &mut body);
    }
    append_footnotes_html(doc, &mut ctx, &mut body);

    let css = build_export_css(theme);
    let escaped_title = escape_html(title);

    format!(
        "<!DOCTYPE html>\n<html lang=\"ko\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{escaped_title}</title>\n<style>\n{css}\n</style>\n</head>\n\
         <body>\n<main class=\"penna-doc\">\n{body}\n</main>\n\
         <script>\n{CAROUSEL_JS}\n</script>\n</body>\n</html>\n"
    )
}

const CAROUSEL_JS: &str = "\
document.querySelectorAll('.penna-carousel').forEach(function(root) {
  var slides = root.querySelectorAll('.penna-slide');
  var dots = root.querySelectorAll('.penna-dot');
  var prev = root.querySelector('[data-dir=\"-1\"]');
  var next = root.querySelector('[data-dir=\"1\"]');
  var idx = 0;
  function show(n) {
    if (!slides.length) return;
    idx = Math.max(0, Math.min(slides.length - 1, n));
    slides.forEach(function(s, i) { s.classList.toggle('active', i === idx); });
    dots.forEach(function(d, i) { d.classList.toggle('active', i === idx); });
    if (prev) prev.disabled = idx === 0;
    if (next) next.disabled = idx === slides.length - 1;
  }
  if (prev) prev.addEventListener('click', function() { show(idx - 1); });
  if (next) next.addEventListener('click', function() { show(idx + 1); });
  show(0);
});";

fn build_export_css(theme: ThemeMode) -> &'static str {
    match theme {
        ThemeMode::Dark => {
            ":root{--bg:#0b0d10;--surface:#14161a;--code:#111318;--pill:#181c24;--pill-fg:#93b4e8;\
             --border:#20242c;--fg:#e6edf3;--fg2:#9ca3af;--muted:#6b7280;--accent:#60a5fa;}\n\
             body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.7 'Pretendard','Malgun Gothic','Segoe UI',sans-serif;}\n\
             .penna-doc{max-width:780px;margin:0 auto;padding:36px 28px 64px;}\n\
             .fm-table{width:100%;border-collapse:collapse;margin-bottom:18px;font-size:13.5px;}\n\
             .fm-table td{padding:3px 0;vertical-align:top;}\n\
             .fm-key{width:84px;color:var(--muted);}\n\
             h1,h2,h3,h4,h5,h6{margin:22px 0 10px;font-weight:700;line-height:1.35;}\n\
             h1{font-size:28px;}h2{font-size:22px;}h3{font-size:18.5px;}h4{font-size:16px;}h6{color:var(--fg2);}\n\
             p{margin:0 0 14px;}a{color:var(--accent);}del{color:var(--muted);}\n\
             code{font-family:'JetBrains Mono','D2Coding','Consolas',monospace;background:var(--pill);color:var(--pill-fg);padding:1px 5px;border-radius:4px;font-size:0.86em;}\n\
             pre{background:var(--code);border:1px solid var(--border);border-radius:8px;padding:12px 16px;overflow-x:auto;margin:14px 0;}\n\
             pre code{background:transparent;color:inherit;padding:0;font-size:13.5px;line-height:1.55;}\n\
             .code-lang{font-size:12px;color:var(--muted);margin-bottom:6px;font-family:'JetBrains Mono',monospace;}\n\
             .alert{border-left:3px solid var(--accent);padding:2px 0 2px 16px;margin:14px 0;}\n\
             .alert-title{font-size:12px;font-weight:700;letter-spacing:0.04em;margin-bottom:4px;}\n\
             .alert-note{border-color:#2f81f7;}.alert-note .alert-title{color:#58a6ff;}\n\
             .alert-tip{border-color:#2ea043;}.alert-tip .alert-title{color:#3fb950;}\n\
             .alert-important{border-color:#8957e5;}.alert-important .alert-title{color:#a371f7;}\n\
             .alert-warning{border-color:#d29922;}.alert-warning .alert-title{color:#d29922;}\n\
             .alert-caution{border-color:#f85149;}.alert-caution .alert-title{color:#f85149;}\n\
             blockquote{border-left:3px solid var(--border);margin:14px 0;padding:2px 0 2px 16px;color:var(--fg2);}\n\
             table.gfm{width:100%;border-collapse:collapse;border:1px solid var(--border);border-radius:8px;overflow:hidden;margin:14px 0;font-size:14px;}\n\
             table.gfm th,table.gfm td{border:1px solid var(--border);padding:9px 14px;}\n\
             table.gfm th{background:var(--surface);font-weight:600;}\n\
             ul.tasks{list-style:none;padding-left:6px;}li.done{color:var(--muted);}\n\
             .task-cb{display:inline-block;width:14px;height:14px;border:1.5px solid var(--accent);border-radius:50%;margin-right:8px;text-align:center;font-size:10px;line-height:14px;color:var(--accent);}\n\
             .asset-mermaid{display:inline-block;background:var(--surface);border-radius:10px;padding:16px 20px;margin:12px 0;max-width:100%;}\n\
             .asset-math{text-align:center;margin:14px 0;}\n\
             .fallback-warn{background:var(--surface);border:1px solid var(--border);border-radius:8px;padding:10px 14px;margin:10px 0 6px;font-family:monospace;font-size:12.5px;}\n\
             .penna-carousel{margin:16px 0;}.penna-cnav{display:flex;align-items:center;justify-content:space-between;margin-bottom:12px;}\n\
             .penna-cnav button{background:#1c2026;color:var(--fg);border:1px solid var(--border);border-radius:14px;padding:4px 14px;cursor:pointer;}\n\
             .penna-cnav button:disabled{opacity:0.45;cursor:default;}\n\
             .penna-dots{display:flex;gap:6px;align-items:center;}.penna-dot{width:6px;height:6px;border-radius:3px;background:var(--muted);}\n\
             .penna-dot.active{width:20px;background:var(--fg);}.penna-slide{display:none;}.penna-slide.active{display:block;}\n\
             hr{border:none;border-top:1px solid var(--border);margin:20px 0;}\n\
             img{max-width:100%;height:auto;border-radius:6px;}"
        }
        ThemeMode::Light => {
            ":root{--bg:#ffffff;--surface:#f6f8fa;--code:#f3f5f8;--pill:#eef1f5;--pill-fg:#24292f;\
             --border:#e5e7eb;--fg:#1f2328;--fg2:#57606a;--muted:#8b949e;--accent:#2563eb;}\n\
             body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.7 'Pretendard','Malgun Gothic','Segoe UI',sans-serif;}\n\
             .penna-doc{max-width:780px;margin:0 auto;padding:36px 28px 64px;}\n\
             .fm-table{width:100%;border-collapse:collapse;margin-bottom:18px;font-size:13.5px;}\n\
             .fm-table td{padding:3px 0;vertical-align:top;}\n\
             .fm-key{width:84px;color:var(--muted);}\n\
             h1,h2,h3,h4,h5,h6{margin:22px 0 10px;font-weight:700;line-height:1.35;}\n\
             h1{font-size:28px;}h2{font-size:22px;}h3{font-size:18.5px;}h4{font-size:16px;}h6{color:var(--fg2);}\n\
             p{margin:0 0 14px;}a{color:var(--accent);}del{color:var(--muted);}\n\
             code{font-family:'JetBrains Mono','D2Coding','Consolas',monospace;background:var(--pill);color:var(--pill-fg);padding:1px 5px;border-radius:4px;font-size:0.86em;}\n\
             pre{background:var(--code);border:1px solid var(--border);border-radius:8px;padding:12px 16px;overflow-x:auto;margin:14px 0;}\n\
             pre code{background:transparent;color:inherit;padding:0;font-size:13.5px;line-height:1.55;}\n\
             .code-lang{font-size:12px;color:var(--muted);margin-bottom:6px;font-family:'JetBrains Mono',monospace;}\n\
             .alert{border-left:4px solid var(--accent);border-radius:4px;padding:10px 16px;margin:14px 0;}\n\
             .alert-title{font-size:12px;font-weight:700;letter-spacing:0.04em;margin-bottom:4px;}\n\
             .alert-note{border-color:#0969da;background:#f0f6ff;}.alert-note .alert-title{color:#0969da;}\n\
             .alert-tip{border-color:#1a7f37;background:#f0fdf4;}.alert-tip .alert-title{color:#1a7f37;}\n\
             .alert-important{border-color:#8250df;background:#faf5ff;}.alert-important .alert-title{color:#8250df;}\n\
             .alert-warning{border-color:#9a6700;background:#fffbeb;}.alert-warning .alert-title{color:#9a6700;}\n\
             .alert-caution{border-color:#cf222e;background:#fef2f2;}.alert-caution .alert-title{color:#cf222e;}\n\
             blockquote{border-left:3px solid var(--border);margin:14px 0;padding:2px 0 2px 16px;color:var(--fg2);}\n\
             table.gfm{width:100%;border-collapse:collapse;border:1px solid var(--border);border-radius:8px;overflow:hidden;margin:14px 0;font-size:14px;}\n\
             table.gfm th,table.gfm td{border:1px solid var(--border);padding:9px 14px;}\n\
             table.gfm th{background:var(--surface);font-weight:600;}\n\
             ul.tasks{list-style:none;padding-left:6px;}li.done{color:var(--muted);}\n\
             .task-cb{display:inline-block;width:14px;height:14px;border:1.5px solid var(--accent);border-radius:50%;margin-right:8px;text-align:center;font-size:10px;line-height:14px;color:var(--accent);}\n\
             .asset-mermaid{display:inline-block;background:var(--surface);border-radius:10px;padding:16px 20px;margin:12px 0;max-width:100%;}\n\
             .asset-math{text-align:center;margin:14px 0;}\n\
             .fallback-warn{background:var(--surface);border:1px solid var(--border);border-radius:8px;padding:10px 14px;margin:10px 0 6px;font-family:monospace;font-size:12.5px;}\n\
             .penna-carousel{margin:16px 0;}.penna-cnav{display:flex;align-items:center;justify-content:space-between;margin-bottom:12px;}\n\
             .penna-cnav button{background:var(--surface);color:var(--fg);border:1px solid var(--border);border-radius:14px;padding:4px 14px;cursor:pointer;}\n\
             .penna-cnav button:disabled{opacity:0.45;cursor:default;}\n\
             .penna-dots{display:flex;gap:6px;align-items:center;}.penna-dot{width:6px;height:6px;border-radius:3px;background:var(--muted);}\n\
             .penna-dot.active{width:20px;background:var(--fg);}.penna-slide{display:none;}.penna-slide.active{display:block;}\n\
             hr{border:none;border-top:1px solid var(--border);margin:20px 0;}\n\
             img{max-width:100%;height:auto;border-radius:6px;}"
        }
    }
}

fn append_frontmatter_html(fm: &Frontmatter, out: &mut String) {
    out.push_str("<table class=\"fm-table\">\n");
    for (k, v) in &fm.entries {
        let _ = writeln!(
            out,
            "<tr><td class=\"fm-key\">{}</td><td>{}</td></tr>",
            escape_html(k),
            escape_html(v)
        );
    }
    out.push_str("</table>\n");
}

fn append_block_html(block: &BlockNode, ctx: &mut ExportCtx<'_>, out: &mut String) {
    match &block.kind {
        BlockKind::Heading {
            level,
            slug,
            inlines,
        } => {
            let lvl = (*level).clamp(1, 6);
            let _ = write!(out, "<h{lvl} id=\"{}\">", escape_html(slug));
            append_inlines_html(inlines, ctx, out);
            let _ = writeln!(out, "</h{lvl}>");
        }
        BlockKind::Paragraph(inlines) => {
            out.push_str("<p>");
            append_inlines_html(inlines, ctx, out);
            out.push_str("</p>\n");
        }
        BlockKind::Alert { kind, blocks } => append_alert_html(*kind, blocks, ctx, out),
        BlockKind::BlockQuote(blocks) => {
            out.push_str("<blockquote>\n");
            for inner in blocks {
                append_block_html(inner, ctx, out);
            }
            out.push_str("</blockquote>\n");
        }
        BlockKind::CodeBlock { language, code } => {
            append_code_html(language.as_deref(), code, ctx, out);
        }
        BlockKind::MathBlock { latex } => append_math_block_html(latex, ctx, out),
        BlockKind::MermaidBlock { source } => append_mermaid_html(source, ctx, out),
        BlockKind::Carousel { slides } => append_carousel_html(slides, ctx, out),
        BlockKind::List {
            ordered,
            start_number,
            items,
        } => append_list_html(*ordered, *start_number, items, ctx, out),
        BlockKind::Table {
            alignments,
            headers,
            rows,
        } => append_table_html(alignments, headers, rows, ctx, out),
        BlockKind::ThematicBreak => out.push_str("<hr>\n"),
        BlockKind::HtmlBlock(raw) => {
            let _ = writeln!(out, "<pre><code>{}</code></pre>", escape_html(raw.trim()));
        }
    }
}

fn append_alert_html(
    kind: AlertKind,
    blocks: &[BlockNode],
    ctx: &mut ExportCtx<'_>,
    out: &mut String,
) {
    let (cls, title) = match kind {
        AlertKind::Note => ("alert-note", "NOTE"),
        AlertKind::Tip => ("alert-tip", "TIP"),
        AlertKind::Important => ("alert-important", "IMPORTANT"),
        AlertKind::Warning => ("alert-warning", "WARNING"),
        AlertKind::Caution => ("alert-caution", "CAUTION"),
    };
    let _ = writeln!(
        out,
        "<div class=\"alert {cls}\"><div class=\"alert-title\">{title}</div>"
    );
    for inner in blocks {
        append_block_html(inner, ctx, out);
    }
    out.push_str("</div>\n");
}

fn append_code_html(language: Option<&str>, code: &str, ctx: &ExportCtx<'_>, out: &mut String) {
    let lang = language.unwrap_or("text");
    let _ = writeln!(
        out,
        "<pre><div class=\"code-lang\">{}</div><code>",
        escape_html(lang)
    );
    let lines = ctx.highlighter.highlight(language, code, ctx.theme);
    for (idx, line) in lines.into_iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        for s in line.spans {
            let _ = write!(
                out,
                "<span style=\"color:#{:02x}{:02x}{:02x}\">{}</span>",
                s.fg.r,
                s.fg.g,
                s.fg.b,
                escape_html(&s.text)
            );
        }
    }
    out.push_str("</code></pre>\n");
}

fn append_math_block_html(latex: &str, ctx: &ExportCtx<'_>, out: &mut String) {
    match ctx.math.render_latex_svg(latex, true, ctx.theme, 16) {
        Ok(svg) => {
            let _ = writeln!(out, "<div class=\"asset-math\">{svg}</div>");
        }
        Err(err) => {
            let _ = writeln!(
                out,
                "<div class=\"fallback-warn\">⚠ {}</div><pre><code>{}</code></pre>",
                escape_html(&err.to_string()),
                escape_html(latex)
            );
        }
    }
}

fn append_mermaid_html(source: &str, ctx: &ExportCtx<'_>, out: &mut String) {
    match render_mermaid_svg(source, ctx.theme) {
        Ok(svg) => {
            let _ = writeln!(out, "<div class=\"asset-mermaid\">{svg}</div>");
        }
        Err(err) => {
            let _ = writeln!(
                out,
                "<div class=\"fallback-warn\">⚠ {}</div><pre><code>{}</code></pre>",
                escape_html(&err.to_string()),
                escape_html(source)
            );
        }
    }
}

fn append_carousel_html(
    slides: &[penna_core::CarouselSlide],
    ctx: &mut ExportCtx<'_>,
    out: &mut String,
) {
    ctx.carousel_seq += 1;
    let id = ctx.carousel_seq;
    let _ = writeln!(out, "<div class=\"penna-carousel\" id=\"car-{id}\">");
    out.push_str("<div class=\"penna-cnav\"><button type=\"button\" data-dir=\"-1\">Previous</button><div class=\"penna-dots\">");
    for i in 0..slides.len() {
        let cls = if i == 0 {
            "penna-dot active"
        } else {
            "penna-dot"
        };
        let _ = write!(out, "<span class=\"{cls}\"></span>");
    }
    out.push_str("</div><button type=\"button\" data-dir=\"1\">Next</button></div>\n");
    for (i, slide) in slides.iter().enumerate() {
        let cls = if i == 0 {
            "penna-slide active"
        } else {
            "penna-slide"
        };
        let _ = writeln!(out, "<div class=\"{cls}\">");
        for b in &slide.blocks {
            append_block_html(b, ctx, out);
        }
        out.push_str("</div>\n");
    }
    out.push_str("</div>\n");
}

fn append_list_html(
    ordered: bool,
    start_number: u64,
    items: &[ListItem],
    ctx: &mut ExportCtx<'_>,
    out: &mut String,
) {
    let has_tasks = items.iter().any(|i| i.checked.is_some());
    if ordered {
        let _ = writeln!(out, "<ol start=\"{start_number}\">");
    } else if has_tasks {
        out.push_str("<ul class=\"tasks\">\n");
    } else {
        out.push_str("<ul>\n");
    }

    for item in items {
        let cls = if item.checked == Some(true) {
            " class=\"done\""
        } else {
            ""
        };
        let _ = write!(out, "<li{cls}>");
        if let Some(checked) = item.checked {
            let mark = if checked { "✓" } else { "&nbsp;" };
            let _ = write!(out, "<span class=\"task-cb\">{mark}</span>");
        }
        for b in &item.blocks {
            append_block_html(b, ctx, out);
        }
        out.push_str("</li>\n");
    }

    out.push_str(if ordered { "</ol>\n" } else { "</ul>\n" });
}

fn append_table_html(
    alignments: &[ColumnAlign],
    headers: &[Vec<InlineNode>],
    rows: &[Vec<Vec<InlineNode>>],
    ctx: &mut ExportCtx<'_>,
    out: &mut String,
) {
    out.push_str("<table class=\"gfm\">\n<thead><tr>");
    for (idx, cell) in headers.iter().enumerate() {
        let align = css_align(alignments.get(idx).copied().unwrap_or(ColumnAlign::None));
        let _ = write!(out, "<th style=\"text-align:{align}\">");
        append_inlines_html(cell, ctx, out);
        out.push_str("</th>");
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for r in rows {
        out.push_str("<tr>");
        for (idx, cell) in r.iter().enumerate() {
            let align = css_align(alignments.get(idx).copied().unwrap_or(ColumnAlign::None));
            let _ = write!(out, "<td style=\"text-align:{align}\">");
            append_inlines_html(cell, ctx, out);
            out.push_str("</td>");
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table>\n");
}

fn append_footnotes_html(doc: &DocumentIr, ctx: &mut ExportCtx<'_>, out: &mut String) {
    if doc.footnotes.is_empty() {
        return;
    }
    out.push_str("<hr>\n<ol class=\"footnotes\">\n");
    for note in &doc.footnotes {
        let _ = write!(out, "<li id=\"fn-{}\">", escape_html(&note.label));
        for b in &note.blocks {
            append_block_html(b, ctx, out);
        }
        out.push_str(" <a href=\"#top\">↩</a></li>\n");
    }
    out.push_str("</ol>\n");
}

fn append_inlines_html(inlines: &[InlineNode], ctx: &ExportCtx<'_>, out: &mut String) {
    for node in inlines {
        match node {
            InlineNode::Text(s) => out.push_str(&escape_html(s)),
            InlineNode::Code(c) => {
                let _ = write!(out, "<code>{}</code>", escape_html(c));
            }
            InlineNode::MathInline(latex) => {
                if let Ok(svg) = ctx.math.render_latex_svg(latex, false, ctx.theme, 13) {
                    let _ = write!(out, "<span class=\"inline-math\">{svg}</span>");
                } else {
                    let _ = write!(out, "<code>{}</code>", escape_html(latex));
                }
            }
            InlineNode::Strong(children) => {
                out.push_str("<strong>");
                append_inlines_html(children, ctx, out);
                out.push_str("</strong>");
            }
            InlineNode::Emphasis(children) => {
                out.push_str("<em>");
                append_inlines_html(children, ctx, out);
                out.push_str("</em>");
            }
            InlineNode::Strikethrough(children) => {
                out.push_str("<del>");
                append_inlines_html(children, ctx, out);
                out.push_str("</del>");
            }
            InlineNode::Link { url, children, .. } => {
                let _ = write!(out, "<a href=\"{}\">", escape_html(url));
                append_inlines_html(children, ctx, out);
                out.push_str("</a>");
            }
            InlineNode::Image { url, alt, .. } => {
                let src = resolve_image_src(url, ctx.base_dir);
                let _ = write!(
                    out,
                    "<img src=\"{}\" alt=\"{}\">",
                    escape_html(&src),
                    escape_html(alt)
                );
            }
            InlineNode::FootnoteRef(label) => {
                let _ = write!(
                    out,
                    "<sup><a href=\"#fn-{}\">{}</a></sup>",
                    escape_html(label),
                    escape_html(label)
                );
            }
            InlineNode::SoftBreak => out.push(' '),
            InlineNode::HardBreak => out.push_str("<br>"),
        }
    }
}

fn css_align(align: ColumnAlign) -> &'static str {
    match align {
        ColumnAlign::None | ColumnAlign::Left => "left",
        ColumnAlign::Center => "center",
        ColumnAlign::Right => "right",
    }
}

fn resolve_image_src(url: &str, base_dir: Option<&Path>) -> String {
    let Some(base) = base_dir else {
        return url.to_string();
    };
    let clean = url.strip_prefix("file:///").unwrap_or(url);
    let candidate = Path::new(clean);
    let full = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        base.join(candidate)
    };
    let Ok(bytes) = fs::read(&full) else {
        return url.to_string();
    };
    let mime = match full
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        _ => return url.to_string(),
    };
    format!("data:{mime};base64,{}", encode_base64(&bytes))
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = usize::from(chunk[0]);
        let b1 = usize::from(*chunk.get(1).unwrap_or(&0));
        let b2 = usize::from(*chunk.get(2).unwrap_or(&0));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(TABLE[(triple >> 18) & 0x3F]));
        out.push(char::from(TABLE[(triple >> 12) & 0x3F]));
        out.push(if chunk.len() > 1 {
            char::from(TABLE[(triple >> 6) & 0x3F])
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            char::from(TABLE[triple & 0x3F])
        } else {
            '='
        });
    }
    out
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

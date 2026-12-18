use std::fmt::Write as _;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use penna_core::{BlockKind, BlockNode, DocumentIr, ListItem, plain_text};

use crate::svg::SvgRasterizer;
use crate::types::{RenderError, ThemeMode};

const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const MARGIN_X: f32 = 44.0;
const TOP_Y: f32 = 48.0;
const BOTTOM_Y: f32 = 790.0;
const FONT_STACK: &str = "Pretendard, Malgun Gothic, Segoe UI, sans-serif";
const MONO_STACK: &str = "JetBrains Mono, D2Coding, Consolas, monospace";

struct PdfPalette {
    bg: &'static str,
    border: &'static str,
    fg: &'static str,
    muted: &'static str,
}

#[derive(Clone, Copy)]
struct TextRunStyle<'a> {
    x: f32,
    font_size: f32,
    line_h: f32,
    color: &'a str,
    bold: bool,
    mono: bool,
}

struct PdfBuilder {
    pages: Vec<String>,
    current: String,
    y: f32,
    palette: PdfPalette,
    title: String,
}

impl PdfBuilder {
    fn new(theme: ThemeMode, title: &str) -> Self {
        let palette = match theme {
            ThemeMode::Light => PdfPalette {
                bg: "#FFFFFF",
                border: "#E5E7EB",
                fg: "#1F2328",
                muted: "#6B7280",
            },
            ThemeMode::Dark => PdfPalette {
                bg: "#0B0D10",
                border: "#20242C",
                fg: "#E6EDF3",
                muted: "#9CA3AF",
            },
        };
        Self {
            pages: Vec::new(),
            current: String::new(),
            y: TOP_Y,
            palette,
            title: title.to_string(),
        }
    }

    fn ensure_space(&mut self, height: f32) {
        if self.y + height > BOTTOM_Y && !self.current.is_empty() {
            self.flush_page();
        }
    }

    fn flush_page(&mut self) {
        let page_num = self.pages.len() + 1;
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{PAGE_W}\" height=\"{PAGE_H}\" viewBox=\"0 0 {PAGE_W} {PAGE_H}\">\
             <rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\
             <text x=\"{MARGIN_X}\" y=\"26\" font-family=\"{FONT_STACK}\" font-size=\"9\" fill=\"{}\">{}</text>\
             {}\
             <text x=\"{}\" y=\"820\" text-anchor=\"end\" font-family=\"{FONT_STACK}\" font-size=\"9\" fill=\"{}\">Page {page_num}</text>\
             </svg>",
            self.palette.bg,
            self.palette.muted,
            escape_xml(&self.title),
            self.current,
            PAGE_W - MARGIN_X,
            self.palette.muted,
        );
        self.pages.push(svg);
        self.current.clear();
        self.y = TOP_Y;
    }

    fn push_wrapped_lines(&mut self, text: &str, style: TextRunStyle<'_>) {
        let max_units =
            ((PAGE_W - MARGIN_X - style.x) / (style.font_size * 0.54)).max(16.0) as usize;
        let family = if style.mono { MONO_STACK } else { FONT_STACK };
        let weight = if style.bold { "700" } else { "400" };
        for line in wrap_text(text, max_units) {
            self.ensure_space(style.line_h);
            let _ = write!(
                self.current,
                "<text x=\"{}\" y=\"{:.1}\" font-family=\"{family}\" font-size=\"{}\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
                style.x,
                self.y + style.font_size,
                style.font_size,
                style.color,
                escape_xml(&line)
            );
            self.y += style.line_h;
        }
    }

    fn push_block(&mut self, block: &BlockNode) {
        let fg = self.palette.fg;
        let muted = self.palette.muted;
        match &block.kind {
            BlockKind::Heading { level, inlines, .. } => {
                let sz = match level {
                    1 => 20.0,
                    2 => 16.0,
                    3 => 13.5,
                    _ => 11.5,
                };
                self.y += 6.0;
                self.push_wrapped_lines(
                    &plain_text(inlines),
                    TextRunStyle {
                        x: MARGIN_X,
                        font_size: sz,
                        line_h: sz * 1.45,
                        color: fg,
                        bold: true,
                        mono: false,
                    },
                );
                self.y += 4.0;
            }
            BlockKind::Paragraph(inlines) => {
                self.push_wrapped_lines(
                    &plain_text(inlines),
                    TextRunStyle {
                        x: MARGIN_X,
                        font_size: 10.5,
                        line_h: 16.5,
                        color: fg,
                        bold: false,
                        mono: false,
                    },
                );
                self.y += 6.0;
            }
            BlockKind::Alert { kind, blocks } => self.push_alert(*kind, blocks),
            BlockKind::BlockQuote(blocks) => {
                for inner in blocks {
                    self.push_block(inner);
                }
            }
            BlockKind::CodeBlock { language, code } => {
                self.push_code_block(language.as_deref(), code);
            }
            BlockKind::MathBlock { latex } => {
                self.push_wrapped_lines(
                    latex,
                    TextRunStyle {
                        x: MARGIN_X + 12.0,
                        font_size: 10.0,
                        line_h: 15.0,
                        color: fg,
                        bold: false,
                        mono: true,
                    },
                );
                self.y += 6.0;
            }
            BlockKind::MermaidBlock { source } => {
                let first_line = source.lines().next().unwrap_or("mermaid");
                self.push_wrapped_lines(
                    &format!("[Mermaid Diagram: {first_line}]"),
                    TextRunStyle {
                        x: MARGIN_X,
                        font_size: 9.5,
                        line_h: 14.0,
                        color: muted,
                        bold: false,
                        mono: true,
                    },
                );
                self.y += 6.0;
            }
            BlockKind::Carousel { slides } => {
                if let Some(first) = slides.first() {
                    for inner in &first.blocks {
                        self.push_block(inner);
                    }
                }
            }
            BlockKind::List {
                ordered,
                start_number,
                items,
            } => {
                self.push_list(*ordered, *start_number, items);
            }
            BlockKind::Table { headers, rows, .. } => self.push_table(headers, rows),
            BlockKind::ThematicBreak => {
                self.ensure_space(12.0);
                let _ = write!(
                    self.current,
                    "<line x1=\"{MARGIN_X}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    self.y + 4.0,
                    PAGE_W - MARGIN_X,
                    self.y + 4.0,
                    self.palette.border
                );
                self.y += 12.0;
            }
            BlockKind::HtmlBlock(raw) => {
                self.push_wrapped_lines(
                    raw.trim(),
                    TextRunStyle {
                        x: MARGIN_X,
                        font_size: 9.0,
                        line_h: 13.0,
                        color: muted,
                        bold: false,
                        mono: true,
                    },
                );
            }
        }
    }

    fn push_alert(&mut self, kind: penna_core::AlertKind, blocks: &[BlockNode]) {
        self.ensure_space(28.0);
        let _ = write!(
            self.current,
            "<rect x=\"{MARGIN_X}\" y=\"{:.1}\" width=\"3\" height=\"14\" fill=\"#60A5FA\"/>",
            self.y + 2.0
        );
        self.push_wrapped_lines(
            &format!("{kind:?}").to_ascii_uppercase(),
            TextRunStyle {
                x: MARGIN_X + 10.0,
                font_size: 9.5,
                line_h: 14.0,
                color: "#60A5FA",
                bold: true,
                mono: false,
            },
        );
        for inner in blocks {
            self.push_block(inner);
        }
    }

    fn push_code_block(&mut self, language: Option<&str>, code: &str) {
        let fg = self.palette.fg;
        let muted = self.palette.muted;
        let label = language.unwrap_or("code");
        self.push_wrapped_lines(
            &format!("[{label}]"),
            TextRunStyle {
                x: MARGIN_X,
                font_size: 9.0,
                line_h: 13.0,
                color: muted,
                bold: true,
                mono: true,
            },
        );
        self.push_wrapped_lines(
            code,
            TextRunStyle {
                x: MARGIN_X + 8.0,
                font_size: 9.0,
                line_h: 13.0,
                color: fg,
                bold: false,
                mono: true,
            },
        );
        self.y += 6.0;
    }

    fn push_table(
        &mut self,
        headers: &[Vec<penna_core::InlineNode>],
        rows: &[Vec<Vec<penna_core::InlineNode>>],
    ) {
        let fg = self.palette.fg;
        let muted = self.palette.muted;
        let header_line: Vec<String> = headers.iter().map(|c| plain_text(c)).collect();
        self.push_wrapped_lines(
            &header_line.join("  |  "),
            TextRunStyle {
                x: MARGIN_X,
                font_size: 9.5,
                line_h: 14.0,
                color: fg,
                bold: true,
                mono: false,
            },
        );
        for row in rows {
            let line: Vec<String> = row.iter().map(|c| plain_text(c)).collect();
            self.push_wrapped_lines(
                &line.join("  |  "),
                TextRunStyle {
                    x: MARGIN_X,
                    font_size: 9.5,
                    line_h: 14.0,
                    color: muted,
                    bold: false,
                    mono: false,
                },
            );
        }
        self.y += 6.0;
    }

    fn push_list(&mut self, ordered: bool, start_number: u64, items: &[ListItem]) {
        for (idx, item) in items.iter().enumerate() {
            let prefix = match item.checked {
                Some(true) => "[x] ".to_string(),
                Some(false) => "[ ] ".to_string(),
                None if ordered => format!("{}. ", start_number + idx as u64),
                None => "• ".to_string(),
            };
            let mut summary = String::new();
            for b in &item.blocks {
                if let BlockKind::Paragraph(inlines) = &b.kind {
                    if !summary.is_empty() {
                        summary.push(' ');
                    }
                    summary.push_str(&plain_text(inlines));
                }
            }
            if !summary.is_empty() {
                let fg = self.palette.fg;
                self.push_wrapped_lines(
                    &format!("{prefix}{summary}"),
                    TextRunStyle {
                        x: MARGIN_X + 8.0,
                        font_size: 10.0,
                        line_h: 15.0,
                        color: fg,
                        bold: false,
                        mono: false,
                    },
                );
            }
        }
        self.y += 4.0;
    }

    fn finish(mut self) -> Vec<String> {
        if !self.current.is_empty() || self.pages.is_empty() {
            self.flush_page();
        }
        self.pages
    }
}

/// Exports a parsed `DocumentIr` as a pure-Rust multi-page A4 PDF 1.4 byte vector (`PRD-02` `F-04.2`).
pub fn export_pdf(
    doc: &DocumentIr,
    theme: ThemeMode,
    title: &str,
    _base_dir: Option<&Path>,
) -> Result<Vec<u8>, RenderError> {
    let mut builder = PdfBuilder::new(theme, title);
    if let Some(fm) = &doc.frontmatter {
        let muted = builder.palette.muted;
        for (k, v) in &fm.entries {
            builder.push_wrapped_lines(
                &format!("{k}: {v}"),
                TextRunStyle {
                    x: MARGIN_X,
                    font_size: 9.0,
                    line_h: 13.0,
                    color: muted,
                    bold: false,
                    mono: true,
                },
            );
        }
        builder.y += 6.0;
    }
    for block in &doc.blocks {
        builder.push_block(block);
    }
    let muted = builder.palette.muted;
    for (idx, note) in doc.footnotes.iter().enumerate() {
        let label = format!("{}. ", idx + 1);
        for b in &note.blocks {
            if let BlockKind::Paragraph(inlines) = &b.kind {
                builder.push_wrapped_lines(
                    &format!("{label}{}", plain_text(inlines)),
                    TextRunStyle {
                        x: MARGIN_X,
                        font_size: 9.5,
                        line_h: 14.0,
                        color: muted,
                        bold: false,
                        mono: false,
                    },
                );
            }
        }
    }

    let svg_pages = builder.finish();
    let rasterizer = SvgRasterizer::new();
    let mut jpeg_pages = Vec::with_capacity(svg_pages.len());

    for svg in svg_pages {
        let rgba = rasterizer.rasterize_svg(&svg, 2.0, 1200)?;
        let rgb: Vec<u8> = rgba
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|px| [px[0], px[1], px[2]])
            .collect();
        let mut jpeg_buf = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_buf, 88);
        encoder
            .encode(
                &rgb,
                rgba.width,
                rgba.height,
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|err| RenderError::ImageDecode(format!("pdf jpeg encode failed: {err}")))?;
        jpeg_pages.push((rgba.width, rgba.height, jpeg_buf));
    }

    Ok(assemble_pdf_1_4(&jpeg_pages))
}

fn assemble_pdf_1_4(pages: &[(u32, u32, Vec<u8>)]) -> Vec<u8> {
    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let mut offsets: Vec<usize> = Vec::new();
    // Object 1: Catalog, Object 2: Pages
    offsets.push(pdf.len());
    pdf.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");

    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 3 + i * 3))
        .collect();
    offsets.push(pdf.len());
    pdf.extend_from_slice(
        format!(
            "2 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n",
            kids.join(" "),
            pages.len()
        )
        .as_bytes(),
    );

    for (i, (w, h, jpeg)) in pages.iter().enumerate() {
        let page_obj = 3 + i * 3;
        let content_obj = page_obj + 1;
        let img_obj = page_obj + 2;

        offsets.push(pdf.len());
        pdf.extend_from_slice(
            format!(
                "{page_obj} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.28 841.89] \
                 /Resources << /XObject << /Im{i} {img_obj} 0 R >> >> /Contents {content_obj} 0 R >>\nendobj\n"
            )
            .as_bytes(),
        );

        let stream = format!("q\n595.28 0 0 841.89 0 0 cm\n/Im{i} Do\nQ\n");
        offsets.push(pdf.len());
        pdf.extend_from_slice(
            format!(
                "{content_obj} 0 obj\n<< /Length {} >>\nstream\n{stream}endstream\nendobj\n",
                stream.len()
            )
            .as_bytes(),
        );

        offsets.push(pdf.len());
        pdf.extend_from_slice(
            format!(
                "{img_obj} 0 obj\n<< /Type /XObject /Subtype /Image /Width {w} /Height {h} \
                 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                jpeg.len()
            )
            .as_bytes(),
        );
        pdf.extend_from_slice(jpeg);
        pdf.extend_from_slice(b"\nendstream\nendobj\n");
    }

    let xref_offset = pdf.len();
    let total_objs = offsets.len() + 1;
    pdf.extend_from_slice(format!("xref\n0 {total_objs}\n0000000000 65535 f \n").as_bytes());
    for off in offsets {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!("trailer\n<< /Size {total_objs} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n")
            .as_bytes(),
    );
    pdf
}

fn wrap_text(input: &str, max_units: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for raw_line in input.lines() {
        let mut current = String::new();
        let mut units = 0usize;
        for ch in raw_line.chars() {
            let w = if ch.is_ascii() { 1 } else { 2 };
            if units + w > max_units && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                units = 0;
            }
            current.push(ch);
            units += w;
        }
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

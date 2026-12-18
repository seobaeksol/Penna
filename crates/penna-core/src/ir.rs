use std::ops::Range;

use serde::{Deserialize, Serialize};

/// Parsed representation of an entire Markdown document (`TECH-02`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentIr {
    /// Optional YAML frontmatter block at the top of the document.
    pub frontmatter: Option<Frontmatter>,
    /// Top-level document block nodes in source order.
    pub blocks: Vec<BlockNode>,
    /// Extracted heading outline for the Table of Contents panel.
    pub toc: Vec<TocItem>,
    /// Mapping from heading slug to top-level `blocks` index.
    pub anchors: Vec<(String, usize)>,
    /// Footnote definitions collected from the document.
    pub footnotes: Vec<FootnoteDef>,
}

/// YAML frontmatter metadata card at the start of a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frontmatter {
    /// Raw YAML text between the `---` fences.
    pub raw: String,
    /// Parsed `key: value` pairs for metadata badge rendering.
    pub entries: Vec<(String, String)>,
    /// Exact UTF-8 byte span covering the opening and closing fences.
    pub source_span: Range<usize>,
}

/// A single block-level Markdown node preserving its exact source byte span.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockNode {
    /// Deterministic content + ordinal hash for incremental diffing and cache keys.
    pub id: u64,
    /// Exact UTF-8 byte span in the original document string.
    pub source_span: Range<usize>,
    /// Specific block variant.
    pub kind: BlockKind,
}

/// Block-level node variants supported by Penna.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    /// ATX or Setext heading (`H1`..`H6`).
    Heading {
        /// Heading level (`1..=6`).
        level: u8,
        /// Unique GitHub-style anchor slug.
        slug: String,
        /// Inline content of the heading.
        inlines: Vec<InlineNode>,
    },
    /// Standard paragraph of inline nodes.
    Paragraph(Vec<InlineNode>),
    /// Promoted GitHub Alert callout (`[!NOTE]`, `[!TIP]`, etc.).
    Alert {
        /// Alert category.
        kind: AlertKind,
        /// Nested blocks inside the alert body.
        blocks: Vec<BlockNode>,
    },
    /// Standard blockquote container.
    BlockQuote(Vec<BlockNode>),
    /// Fenced or indented source code block.
    CodeBlock {
        /// Optional language tag (e.g. `rust`, `toml`).
        language: Option<String>,
        /// Raw code contents.
        code: String,
    },
    /// Display math block (`$$...$$` or `\[...\]`).
    MathBlock {
        /// Raw LaTeX expression without delimiters.
        latex: String,
    },
    /// Mermaid diagram code block promoted for pure-Rust SVG/RGBA rendering.
    MermaidBlock {
        /// Raw Mermaid diagram source.
        source: String,
    },
    /// Antigravity 4-backtick `carousel` slide deck block.
    Carousel {
        /// Ordered slides split on `<!-- slide -->`.
        slides: Vec<CarouselSlide>,
    },
    /// Ordered or unordered list.
    List {
        /// `true` for ordered (`1.`), `false` for bullet (`-`/`*`).
        ordered: bool,
        /// Starting item number for ordered lists.
        start_number: u64,
        /// List items.
        items: Vec<ListItem>,
    },
    /// GitHub Flavored Markdown table.
    Table {
        /// Per-column horizontal alignments.
        alignments: Vec<ColumnAlign>,
        /// Header cell contents.
        headers: Vec<Vec<InlineNode>>,
        /// Body rows of cell contents.
        rows: Vec<Vec<Vec<InlineNode>>>,
    },
    /// Horizontal rule (`---`, `***`).
    ThematicBreak,
    /// Raw HTML block.
    HtmlBlock(String),
}

/// GitHub Alert severity/type variants (`PRD-02` `F-01.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AlertKind {
    /// Informational note (`[!NOTE]`).
    Note,
    /// Helpful tip (`[!TIP]`).
    Tip,
    /// Important highlight (`[!IMPORTANT]`).
    Important,
    /// Warning callout (`[!WARNING]`).
    Warning,
    /// Critical caution (`[!CAUTION]`).
    Caution,
}

/// Column alignment in a GFM table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColumnAlign {
    /// No explicit alignment specified.
    None,
    /// Left-aligned (`:---`).
    Left,
    /// Center-aligned (`:---:`).
    Center,
    /// Right-aligned (`---:`).
    Right,
}

/// A single item within a Markdown list, optionally carrying a task-list checkbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListItem {
    /// `Some(true)` = checked, `Some(false)` = unchecked, `None` = plain item.
    pub checked: Option<bool>,
    /// Exact 3-byte `[ ]` or `[x]` span in the original document for surgical edits.
    pub checkbox_span: Option<Range<usize>>,
    /// Nested blocks inside the list item.
    pub blocks: Vec<BlockNode>,
}

/// A single slide inside an Antigravity `carousel` block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarouselSlide {
    /// Zero-based slide index.
    pub index: usize,
    /// Parsed Markdown blocks within this slide.
    pub blocks: Vec<BlockNode>,
}

/// Entry in the document Table of Contents outline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TocItem {
    /// Heading level (`1..=6`).
    pub level: u8,
    /// Plain-text heading title.
    pub title: String,
    /// Unique GitHub-style anchor slug.
    pub slug: String,
    /// Exact UTF-8 byte span of the heading in the source document.
    pub source_span: Range<usize>,
}

/// A GFM footnote definition (`[^label]: ...`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FootnoteDef {
    /// Footnote identifier label.
    pub label: String,
    /// Parsed blocks forming the footnote body.
    pub blocks: Vec<BlockNode>,
    /// Exact UTF-8 byte span of the definition.
    pub source_span: Range<usize>,
}

/// Inline Markdown node variants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InlineNode {
    /// Plain text run.
    Text(String),
    /// Emphasized (`*italic*`) span.
    Emphasis(Vec<InlineNode>),
    /// Strongly emphasized (`**bold**`) span.
    Strong(Vec<InlineNode>),
    /// Strikethrough (`~~deleted~~`) span.
    Strikethrough(Vec<InlineNode>),
    /// Inline code span (`` `code` ``).
    Code(String),
    /// Inline LaTeX math expression (`$...$` or `\(...\)`).
    MathInline(String),
    /// Hyperlink (`[text](url "title")`).
    Link {
        /// Destination URL or relative file path.
        url: String,
        /// Optional link title.
        title: String,
        /// Visible link text/children.
        children: Vec<InlineNode>,
    },
    /// Embedded image (`![alt](url "title")`).
    Image {
        /// Image URL or relative path.
        url: String,
        /// Optional image title.
        title: String,
        /// Alternative text.
        alt: String,
    },
    /// Inline footnote reference (`[^label]`).
    FootnoteRef(String),
    /// Soft line break.
    SoftBreak,
    /// Explicit hard line break.
    HardBreak,
}

/// Extracts concatenated plain text from a slice of inline nodes.
pub fn plain_text(inlines: &[InlineNode]) -> String {
    let mut out = String::new();
    append_plain_text(inlines, &mut out);
    out
}

fn append_plain_text(inlines: &[InlineNode], out: &mut String) {
    for node in inlines {
        match node {
            InlineNode::Text(s) | InlineNode::Code(s) | InlineNode::MathInline(s) => {
                out.push_str(s);
            }
            InlineNode::Emphasis(children)
            | InlineNode::Strong(children)
            | InlineNode::Strikethrough(children)
            | InlineNode::Link { children, .. } => append_plain_text(children, out),
            InlineNode::Image { alt, .. } => out.push_str(alt),
            InlineNode::FootnoteRef(label) => {
                out.push('[');
                out.push('^');
                out.push_str(label);
                out.push(']');
            }
            InlineNode::SoftBreak | InlineNode::HardBreak => out.push(' '),
        }
    }
}

/// Computes a deterministic 64-bit FNV-1a hash for `BlockNode.id`.
pub(crate) fn stable_block_id(tag: &str, raw_slice: &str, ordinal: usize) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in tag.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash ^= 0xff;
    hash = hash.wrapping_mul(0x0100_0000_01b3);
    for byte in raw_slice.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    for byte in ordinal.to_le_bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

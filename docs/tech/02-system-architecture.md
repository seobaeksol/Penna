# System Architecture Specification

| Field | Value |
| :--- | :--- |
| **Document ID** | `TECH-02` |
| **Version** | `v1.0` |
| **Date** | `2026-12-17` |
| **Status** | `Ready for Kickoff` |

---

## 1. Layered Workspace Architecture

Penna is engineered around **UI-Framework-Agnostic Domain Cores**. All Markdown parsing, intermediate representation, rope text editing, syntax highlighting, diagram/math rasterization, and filesystem watching are decoupled from the GUI shell (`penna-app`).

```mermaid
flowchart TD
    subgraph AppLayer["UI Shell Layer (crates/penna-app)"]
        UI["Iced Windows / Tabs / Split, Reader & Live Views / Theme / i18n"]
    end

    subgraph EngineLayer["Domain & Rendering Engines"]
        Editor["crates/penna-editor (Ropey Buffer, Undo/Redo, Slash & Smart Edit)"]
        Render["crates/penna-render (Syntect, Mermaid/LaTeX->SVG->tiny-skia, LRU Cache)"]
    end

    subgraph CoreLayer["Core Domain (crates/penna-core)"]
        IR["Document IR, pulldown-cmark Parser, Alerts/Carousel/TOC, Span Edit"]
    end

    subgraph InfraLayer["OS & File Services (crates/penna-fs)"]
        FS["Atomic Save, notify Watcher, Assets Dir, config.toml"]
    end

    UI --> Editor
    UI --> Render
    UI --> IR
    UI --> FS
    Editor --> IR
    Render --> IR
    Render --> FS
```

---

## 2. Cargo Workspace Crate Boundaries

All 4 domain crates enforce `#![forbid(unsafe_code)]`, verified automatically on every run of `cargo verify`:

| Crate | Allowed Dependencies | Responsibilities | Forbidden |
| :--- | :--- | :--- | :--- |
| `penna-core` | `pulldown-cmark`, `serde`, `thiserror` | Markdown parsing, `DocumentIr`, GitHub Alerts/Carousel/Frontmatter promotion, TOC extraction, byte-span `Range<usize>` surgical edits | File I/O (`std::fs`, `notify`, `tempfile`), OS dialogs (`rfd`), sibling crates, GUI crates |
| `penna-editor` | `penna-core`, `ropey`, `serde`, `thiserror` | Text buffer, selections, Undo/Redo coalescing, smart list/quote continuation, slash snippets, table helpers, search/replace | GUI event loops, `penna-render`, `penna-fs`, `penna-app` |
| `penna-render` | `penna-core`, `syntect`, `mermaid-rs-renderer`, `latex-rust`, `resvg`, `usvg`, `tiny-skia`, `image`, `lru`, `blake3` | Syntax highlighting, Mermaid/LaTeX -> SVG -> RGBA rasterization, image decoding, worker pool, `128 MB` LRU cache, HTML/PDF export | GUI crates, returning UI widget types (returns pure RGBA buffers or style spans only) |
| `penna-fs` | `notify`, `notify-debouncer-mini`, `tempfile`, `serde`, `toml`, `directories`, `blake3` | Atomic writes, external change watcher (`last_self_write_hash`), `./assets/` image saving, `config.toml` & Portable marker detection, workspace scan | Markdown parsers (`pulldown-cmark`, `comrak`), sibling crates, GUI crates |
| `penna-app` | Workspace 4 crates + `iced`, `rfd`, `sys-locale`, `tracing-subscriber` | Desktop window shell, Compact/Native titlebar, tabs, Reader/Split/Live views, shortcuts, dialogs, Settings, runtime i18n | Duplicating parsing or editing business logic inside the UI shell |

---

## 3. Core Domain Data Model (`penna-core` / `penna-render`)

Every IR node preserves its exact UTF-8 byte range (`source_span: Range<usize>`) and a stable `block_id: u64` for incremental layout and asset caching:

```rust
use std::ops::Range;

/// Complete parsed representation of a Markdown document.
#[derive(Debug, Clone)]
pub struct DocumentIr {
    pub frontmatter: Option<Frontmatter>,
    pub blocks: Vec<BlockNode>,
    pub toc: Vec<TocItem>,
    /// Heading anchor slug -> index into `blocks` for fast internal jumps.
    pub anchors: Vec<(String, usize)>,
}

#[derive(Debug, Clone)]
pub struct Frontmatter {
    pub raw: String,
    pub entries: Vec<(String, String)>,
    pub source_span: Range<usize>,
}

#[derive(Debug, Clone)]
pub struct BlockNode {
    /// Content + ordinal hash used for incremental diffing and cache keys.
    pub id: u64,
    pub source_span: Range<usize>,
    pub kind: BlockKind,
}

#[derive(Debug, Clone)]
pub enum BlockKind {
    Heading {
        level: u8,
        slug: String,
        inlines: Vec<InlineNode>,
    },
    Paragraph(Vec<InlineNode>),
    Alert {
        kind: AlertKind,
        blocks: Vec<BlockNode>,
    },
    BlockQuote(Vec<BlockNode>),
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    MathBlock {
        latex: String,
    },
    MermaidBlock {
        source: String,
    },
    Carousel {
        slides: Vec<CarouselSlide>,
    },
    List {
        ordered: bool,
        start_number: u64,
        items: Vec<ListItem>,
    },
    Table {
        alignments: Vec<ColumnAlign>,
        headers: Vec<Vec<InlineNode>>,
        rows: Vec<Vec<Vec<InlineNode>>>,
    },
    ThematicBreak,
    HtmlBlock(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

#[derive(Debug, Clone)]
pub struct ListItem {
    /// `Some(true)` = checked, `Some(false)` = unchecked, `None` = plain item.
    pub checked: Option<bool>,
    /// Exact 3-byte `[ ]` / `[x]` slice for Reader Mode surgical toggles.
    pub checkbox_span: Option<Range<usize>>,
    pub blocks: Vec<BlockNode>,
}

#[derive(Debug, Clone)]
pub struct CarouselSlide {
    pub index: usize,
    pub blocks: Vec<BlockNode>,
}

#[derive(Debug, Clone)]
pub struct TocItem {
    pub level: u8,
    pub title: String,
    pub slug: String,
    pub source_span: Range<usize>,
}
```

### Async Raster Asset Cache Key (`penna-render`)

Mermaid diagrams, LaTeX equations, and local images are keyed by an immutable descriptor so theme toggles and layout resizes hit cached textures cleanly:

```rust
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct RenderAssetKey {
    pub kind: AssetKind,          // Mermaid | MathBlock | MathInline | LocalImage
    pub content_hash: u64,        // Raw source or file path + mtime hash
    pub theme_variant: ThemeMode, // Light | Dark
    pub scale_x100: u16,          // HiDPI scale factor (e.g., 150 = 1.5x)
    pub max_width_px: u32,        // Column width constraint
}
```

---

## 4. Non-Blocking Editing, Parsing & Async Render Pipeline

Heavy operations (Mermaid graph layout, LaTeX box typesetting, high-DPI SVG/image decoding) never execute on the UI thread:

```mermaid
sequenceDiagram
    participant User as User Input
    participant UI as penna-app (UI Thread)
    participant Ed as penna-editor (Ropey)
    participant Core as penna-core (Parser)
    participant Pool as penna-render (Worker Pool)

    User->>UI: Keystroke (e.g., char / Enter)
    UI->>Ed: apply_edit(delta) [< 1ms]
    Ed-->>UI: Repaint editor buffer (< 16ms)

    Note over UI,Core: Trigger background parse after 50-80ms debounce
    UI->>Core: parse_ir(snapshot_rope)
    Core-->>UI: DocumentIr + BlockId Diff
    UI->>UI: Relayout prose, tables, and Alerts immediately

    loop Uncached Mermaid / Math / Image blocks
        UI->>Pool: RenderJob(RenderAssetKey, source)
        Note over Pool: Generate SVG & tiny-skia RGBA on background thread
        Pool-->>UI: AssetReady(RenderAssetKey, Arc<RgbaImage>)
        UI->>UI: Swap placeholder for rasterized texture
    end
```

---

## 5. Core Mechanisms

### 5.1 Bidirectional Scroll Sync (Split Mode)
1. **Editor -> Preview:** Convert the top visible editor line `top_line` into a byte offset `b` via `ropey::Rope::line_to_byte(top_line)`.
2. Since `DocumentIr.blocks` is sorted by ascending `source_span.start`, locate containing block `i` in `O(log N)` using `partition_point`.
3. Interpolate within block `i` using `ratio = (b - block.start) / (block.end - block.start)` to compute preview scroll position.
4. **Preview -> Editor:** Invert the top visible preview block's progress to its byte offset and jump the editor line position.
5. **Echo Loop Prevention:** Guard mutual scroll notifications for one frame with a source flag.

### 5.2 Surgical Edit (Reader Mode Checkbox Toggle)
When a user clicks a task checkbox (`ListItem.checkbox_span`) in Reader Mode:
1. `penna-core::toggle_checkbox_in_place()` verifies and swaps only the exact 3-byte `[ ]` <-> `[x]` slice.
2. Surrounding indentation, comments, blank lines, and `CRLF`/`LF` line endings remain untouched bit-for-bit.
3. `penna-fs` atomically writes the buffer and updates `last_self_write_hash` so the file watcher suppresses the self-induced event.

### 5.3 External File Change Handling (AI Agent Collaboration)
1. When `notify` reports a modification event, `penna-fs` debounces (`200 ms`) and computes the file's `blake3` hash.
2. If the hash matches `last_self_write_hash`, the event is ignored as a self-write echo.
3. Otherwise:
   - `is_dirty == false`: Read the disk file, re-parse `DocumentIr`, preserve scroll position, and auto-reload.
   - `is_dirty == true`: Preserve local edits and raise the sticky **Conflict Banner** (`Reload from Disk` / `Keep My Edits`).

---

## 6. Performance & Memory Strategy

1. **Virtualized Block Rendering:** Mount only blocks within the visible viewport buffer (`+-800px`) for smooth `>= 60 FPS` (`120 FPS` target) scrolling on 10,000+ line documents.
2. **Bounded LRU Cache:** Cap decoded RGBA assets in `penna-render` at `128 MB`, evicting least-recently-used textures automatically.
3. **Thumbnail Downsampling:** Decode large local images at column width (`max_width_px * scale_factor`) for inline rendering, reserving full resolution for the Lightbox modal.
4. **`O(1)` Rope Snapshots:** Share immutable `ropey::Rope` snapshots across threads with zero full-document copies.

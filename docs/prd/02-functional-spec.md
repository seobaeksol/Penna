# Functional Specification

| Field | Value |
| :--- | :--- |
| **Document ID** | `PRD-02` |
| **Version** | `v1.0` |
| **Date** | `2026-12-17` |
| **Status** | `Ready for Kickoff` |

---

## 1. Release Milestones & Priority Matrix

Feature priorities are classified using MoSCoW (**Must / Should / Could**) and mapped to release milestones:

- **`MVP (v0.1 ~ v0.2)`**: Validates visual quality of the pure-Rust viewer (Reader Mode), responsive Split Mode editing, and external file-change watching.
- **`v1.0 Public`**: General-availability desktop release with workspace file tree, multi-tab strip, Live Hybrid editing, HTML/PDF export, and Windows Installer / Portable packaging.
- **`v1.5+ Expansion`**: Official macOS/Linux packages, custom theme presets, inline document comments, and optional `tree-sitter` highlighting.

| Feature ID | Area | Feature Name | Priority | Target Milestone |
| :--- | :--- | :--- | :--- | :--- |
| `F-01.1` | Rendering | Full GFM standard syntax rendering | Must | `v0.1 (Reader)` |
| `F-01.2` | Rendering | GitHub Alerts (`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`) | Must | `v0.1 (Reader)` |
| `F-01.3` | Rendering | Code block syntax highlighting + language badge + one-click copy | Must | `v0.1 (Reader)` |
| `F-01.4` | Rendering | Pure-Rust LaTeX math (inline & display blocks) | Must | `v0.1 (Reader)` |
| `F-01.5` | Rendering | Pure-Rust Mermaid diagrams & graceful error fallback | Must | `v0.1 (Reader)` |
| `F-01.6` | Rendering | Antigravity-style Carousel blocks (```` ````carousel ````) | Should | `v0.1 (Reader)` |
| `F-01.7` | Rendering | Local images/SVG, Lightbox zoom modal, YAML Frontmatter card | Must | `v0.1 (Reader)` |
| `F-02.1` | Editing UX | Reader Mode (read-only view + direct checkbox toggle) | Must | `v0.1 (Reader)` |
| `F-02.2` | Editing UX | Split Mode (source editor + live preview + bidirectional scroll sync) | Must | `v0.2 (Split)` |
| `F-02.3` | Editing UX | Formatting toolbar & slash-command palette (`/alert`, `/mermaid`, `/table`, etc.) | Must | `v0.2 (Split)` |
| `F-02.4` | Editing UX | Smart list/quote continuation, indent/outdent, Undo/Redo, image paste/drop | Must | `v0.2 (Split)` |
| `F-02.5` | Editing UX | Live Hybrid Mode (inline block editing) & table editing helpers | Should | `v1.0` |
| `F-03.1` | Files & Nav | CLI / drag-and-drop open, external change watcher & auto-reload / conflict banner | Must | `v0.1 ~ v0.2` |
| `F-03.2` | Files & Nav | Table of Contents (TOC) outline panel, in-document Find/Replace (`Ctrl+F` / `Ctrl+H`) | Must | `v0.1 ~ v0.2` |
| `F-03.3` | Files & Nav | Workspace folder tree, multi-tabs, Quick Open (`Ctrl+P`), recent files | Should | `v1.0` |
| `F-04.1` | Config/Export | Light/Dark/System theme, readable width/font/line-height (`config.toml`) | Must | `v0.1 ~ v0.2` |
| `F-04.2` | Config/Export | Single-file HTML & PDF export, OS `.md` file associations | Should | `v1.0` |
| `F-04.3` | Extensibility | Inline comments, custom theme presets, optional `tree-sitter` backend | Could | `v1.5+` |

---

## 2. F-01: Markdown Rendering Engine

### F-01.1 GFM Standard Syntax
- **Scope:** Headings (`H1`–`H6`), Bold, Italic, Strikethrough (`~~text~~`), Ordered/Unordered Lists (nested), Task Lists (`- [ ]`, `- [x]`), Tables (left/center/right alignment), Blockquotes (nested), Footnotes (`[^1]`), Autolinks, Horizontal Rules (`---`, `***`).
- **Acceptance Criteria (AC):**
  - Passes core CommonMark and GFM specification cases; wide tables never break layout and handle horizontal overflow cleanly.
  - Every heading (`H1`–`H6`) receives a deterministic anchor slug for TOC navigation and internal `#heading-slug` hyperlinks.

### F-01.2 GitHub Alerts (Callouts)
- **Syntax:** Promote blockquotes whose first line starts with `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or `[!CAUTION]` into styled Alert blocks.
- **Acceptance Criteria (AC):**
  - All 5 Alert variants render with distinct accent colors, left semantic bar (`3px`–`4px`), and case-insensitive marker matching (`[!note]` supported).
  - Multiple paragraphs, nested lists, and inline code inside an Alert remain cleanly contained within the Alert structure.

### F-01.3 Code Blocks & Syntax Highlighting
- **Behavior:** Language-tagged fenced code blocks (e.g., ```` ```rust ````) render with theme-matched syntax highlighting.
- **Acceptance Criteria (AC):**
  - Top-right header displays the language badge (e.g., `rust`, `toml`, `powershell`) and a **one-click Copy button** with `Copied` feedback.
  - Optional line numbers can be toggled in Settings; 5,000+ line code blocks scroll smoothly without frame drops.

### F-01.4 LaTeX Math Rendering
- **Syntax:**
  - Inline math: `` `$...$` `` and `` `\(...\)` `` (currency expressions like `\$100` or spaced `$ 100` must remain plain prose without false positives).
  - Display math: `` `$$...$$` `` and `` `\[...\]` `` (centered canvas presentation with overflow handling).
- **Acceptance Criteria (AC):**
  - Pure-Rust math layout renders fractions, integrals, matrices, Greek letters, and `align`/`cases` blocks as crisp high-DPI rasters without Chromium or Node.js.
  - Malformed LaTeX never crashes the app and falls back to the raw LaTeX source with an error badge.

### F-01.5 Mermaid Diagram Rendering
- **Supported Diagrams (Primary):** `flowchart` / `graph`, `sequenceDiagram`, `stateDiagram-v2`, `classDiagram`, `erDiagram`, `pie`, `xychart-beta`, `gantt`.
- **Acceptance Criteria (AC):**
  - Adapts diagram backgrounds, strokes, and label contrast automatically to Light/Dark theme modes.
  - Rasterizes asynchronously on background workers without blocking UI opening or typing.
  - Unsupported diagram syntax or invalid headers never panic and gracefully fall back to a warning badge + original source code card.

### F-01.6 Antigravity-Style Carousel Blocks
- **Syntax:** Fenced blocks of 4+ backticks tagged `carousel` split slides via `<!-- slide -->` HTML comments:
  `````markdown
  ````carousel
  ![Before](assets/before.png)
  <!-- slide -->
  ```rust
  fn hello() { println!("After"); }
  ```
  ````
  `````
- **Acceptance Criteria (AC):**
  - Slide navigation via `Previous` / `Next` pill controls, centered dot indicators, and keyboard arrow support.
  - Each slide renders arbitrary nested Markdown (images, code blocks, tables, prose).

### F-01.7 Media, Hyperlinks & Frontmatter
- **Images/SVG:** Load relative paths (`./images/arch.png`), absolute paths, and `file://` URIs scaled to fit the reading column; clicking opens a **Lightbox modal** (`Esc` to close) showing native pixel dimensions.
- **Links:** Open `http://` and `https://` in the OS default browser; open relative `.md` links directly inside Penna; report missing local targets gracefully.
- **YAML Frontmatter:** Render leading `--- ... ---` metadata as a clean two-column key-value block (`title`, `author`, `date`, `tags`).

---

## 3. F-02: Editing Experience

### F-02.1 Three View & Edit Modes

| Mode | Milestone | Behavior |
| :--- | :--- | :--- |
| **1. Reader Mode** | `v0.1` | Hides editor chrome to prioritize reading focus. Clicking any **Task List checkbox (`- [ ]`)** performs a surgical 3-byte `[ ]` <-> `[x]` disk update without re-serializing formatting. |
| **2. Split Mode** | `v0.2` | Left `ropey`-backed Markdown source editor + right live rendered preview with bidirectional scroll sync. |
| **3. Live Hybrid Mode** | `v1.0` | Displays the rendered document by default and switches individual clicked blocks into inline source editors with table helpers. |

### F-02.2 Formatting Snippets & Slash Commands (`v0.2`)
- **Snippet Toolbar:** Quick buttons for `H2`, `Todo`, `Alert`, `Code`, `Math`, `Mermaid`, `Table`, and `Carousel`.
- **Slash Commands (`/`):** Typing `/` at line start or after whitespace inserts rich blocks (suppressed when Korean IME composition is active):
  - `/h1`, `/h2`, `/h3`: Heading templates
  - `/todo`: Checklist `- [ ] `
  - `/alert`: `> [!NOTE]` callout template
  - `/code`: Fenced code block
  - `/math`: `$$ ... $$` display math block
  - `/mermaid`: Starter `flowchart TD` diagram
  - `/table`: Default `3x3` Markdown table
  - `/carousel`: ```` ````carousel ```` multi-slide boilerplate

### F-02.3 Smart Typing & Media Drop (`v0.2`)
- **Smart List / Blockquote Continuation:** Pressing `Enter` on `- `, `* `, `1. `, `- [ ] `, or `> ` continues the prefix (auto-incrementing numbered lists) and exits cleanly on an empty item.
- **Indent / Outdent:** `Tab` / `Shift+Tab` adjusts list nesting depth.
- **Inline Wrapping:** Wrapping selected prose with `**`, `*`, or `` ` `` toggles formatting markers cleanly.
- **Image Drag-and-Drop / Paste:** Saves dropped images into `./assets/` (configurable) with timestamped filenames (`pasted-YYYYMMDD-HHMMSS.png`) and inserts `![image](assets/...)`.
- **Undo/Redo:** Coalesces continuous typing transactions by word boundaries / pauses for natural `Ctrl+Z` / `Ctrl+Y`.

### F-02.4 Table Editing Helpers (`v1.0`)
- When editing a Markdown table in Live Hybrid mode, inline controls offer **+ Row**, **+ Col**, and **Format** (column-width alignment).

---

## 4. F-03: Files, Workspace & Navigation

### F-03.1 File Opening & External Change Watching (`v0.1 ~ v0.2`)
- **Entry Points:** CLI (`penna path/to/file.md`), Windows Explorer Open With / file associations, drag-and-drop, native open dialogs (`Ctrl+O` / `Ctrl+Shift+O`), and recent history.
- **External Change Watcher (`notify` + `blake3`):**
  - **Clean buffer (no unsaved edits):** Automatically reloads the disk changes while preserving scroll position and shows a status toast.
  - **Dirty buffer (unsaved local edits):** Never overwrites local work; displays a sticky **Conflict Banner** (`Reload from Disk` / `Keep My Edits`).
- **Atomic Writes:** Writes to a temporary file in the same directory and atomically persists to avoid partial-write corruption.

### F-03.2 Outline TOC & Find/Replace (`v0.1 ~ v0.2`)
- **Outline TOC:** Collapsible right-hand panel listing `H1`–`H4` headings that jumps smoothly to the heading byte offset on click.
- **Find & Replace (`Ctrl+F` / `Ctrl+H`):** Live match counter (`N matches`) and batch replace across the active buffer.

### F-03.3 Workspace Tree & Multi-Tab Strip (`v1.0`)
- **Folder Tree:** Recursively scans `.md`/`.markdown` files while ignoring `.git`, `node_modules`, `target`, etc.
- **Multi-Tabs:** Supports opening multiple documents with middle-click close, reopen closed tab (`Ctrl+Shift+T`), horizontal wheel scroll, and `"..."` overflow tab switcher.
- **Quick Open (`Ctrl+P`):** Fuzzy filename search across the active workspace.

---

## 5. F-04: Personalization, Export & Shortcuts

### F-04.1 Configuration (`config.toml`)
- **Appearance & Language:** `System` / `Light` / `Dark` themes; `Compact` / `Native` titlebar style; automatic OS locale UI (`System`, `en`, `ko`, `ja`, `zh-CN`).
- **Typography & Layout:** Readable column presets (`Narrow 640px`, `Medium 780px`, `Wide 960px`, `Full`), font size (`14px`–`22px`), line height (`1.5`–`1.9`), bundled & custom prose/monospace fonts.
- **Config Paths:** Portable mode (`penna.portable` beside `penna.exe` -> `<exe_dir>\config.toml` & `<exe_dir>\fonts\`) or Installed mode (`%APPDATA%\Penna\config.toml` & `fonts\`).

### F-04.2 Export (`v1.0`)
- **Standalone HTML5 Export:** Bundles themed CSS, syntax colors, SVG diagrams/math, and embedded assets into a self-contained `.html` file.
- **PDF 1.4 Export:** Multi-page paginated A4 output written directly in pure Rust.

### F-04.3 Default Keybindings

| Action | Windows / Linux | macOS | Notes |
| :--- | :--- | :--- | :--- |
| Open File / New Tab | `Ctrl+O` / `Ctrl+N` | `Cmd+O` / `Cmd+N` | |
| Open Workspace Folder | `Ctrl+Shift+O` | `Cmd+Shift+O` | |
| Save / Save As | `Ctrl+S` / `Ctrl+Shift+S` | `Cmd+S` / `Cmd+Shift+S` | |
| Switch Mode (Reader <-> Split) | `Ctrl+E` | `Cmd+E` | |
| Toggle Sidebar / Outline TOC | `Ctrl+B` / `Ctrl+Shift+L` | `Cmd+B` / `Cmd+Shift+L` | |
| Find / Replace | `Ctrl+F` / `Ctrl+H` | `Cmd+F` / `Cmd+H` | |
| Quick Open | `Ctrl+P` | `Cmd+P` | `v1.0` |
| Reopen Closed Tab | `Ctrl+Shift+T` | `Cmd+Shift+T` | `v1.0` |
| Open Settings | `Ctrl+,` | `Cmd+,` | `v1.0` |

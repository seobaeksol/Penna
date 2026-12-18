# Tech Stack Evaluation & Architecture Decision Records

| Field | Value |
| :--- | :--- |
| **Document ID** | `TECH-01` |
| **Version** | `v1.0` |
| **Date** | `2026-12-17` |
| **Status** | `Ready for Kickoff` |

---

## 1. Technology Selection Principles

1. **100% Pure Rust (Zero WebView / Zero Node.js):** Must run solely as a native Rust binary and GPU rendering pipeline—no Electron, Tauri OS WebView, or headless Chromium.
2. **Windows-First Excellence + Cross-Platform Core:** Target Windows (`Win32` + `DirectWrite` + Korean IME) first while isolating OS-specific adapters inside `penna-fs` and `penna-app` so macOS/Linux ports remain clean.
3. **GUI-Agnostic Domain Core:** Markdown parsing, IR representation, rope text buffers, syntax highlighting, and diagram/math SVG generation must never depend on any GUI framework crate.
4. **Minimal C/C++ Build Surface:** Prefer pure-Rust crates so default `cargo build` succeeds without external C/C++ toolchains or CLI tools.

---

## 2. ADR-01: GUI Framework (`GPUI` vs `Iced` vs `egui` vs `Slint`)

### Candidate Matrix

| Criterion | **GPUI** (`zed-industries/gpui`) | **Iced** (`iced-rs/iced`) | **egui** (`emilk/egui`) | **Slint** (`slint-ui/slint`) |
| :--- | :--- | :--- | :--- | :--- |
| **Paradigm** | Retained hybrid + declarative styling | Elm architecture (`State/Msg/Update/View`) | Immediate Mode (`eframe`) | Dedicated `.slint` DSL + Rust |
| **Render Backend** | GPU-accelerated (DirectX 11 / Metal / Vulkan) | `wgpu` + `tiny-skia` fallback | OpenGL / `wgpu` | Skia / FemtoVG / Software |
| **Typography Quality** | **Very High** (Zed engine, DirectWrite/CoreText) | **High** (`cosmic-text`) | Fair (limited fine editorial control) | High (higher custom mixed-text cost) |
| **Editor & Layout Fit** | **Best** (Flexbox layout, text/cursor primitives) | Strong (clean Elm state model, custom widgets straightforward) | Fair (fast prototyping, limited editorial polish) | Fair (strong for fixed forms, verbose for dynamic trees) |
| **Windows / Korean IME** | Win32/DirectWrite (requires Phase 0 Spike A verification) | `winit` IME + `cosmic-text` shaping | `winit` (common CJK preedit edge issues) | Good |
| **License** | Apache-2.0 | MIT | MIT / Apache-2.0 | GPLv3 or Commercial |

### Decision: **GPUI Primary with Iced Fallback (Executed -> Iced Selected)**

> [!IMPORTANT]
> **Decision (ADR-01):** Evaluate **GPUI** (`zed-industries/gpui`) as primary GUI shell for `120 FPS` Flexbox-style layouts, with **Iced (`iced 0.14.0`, `wgpu` + `tiny-skia` + `cosmic-text`)** as the immediate architectural fallback if Phase 0 Spike A encounters Windows Korean IME or MSVC build blockers within the 3-day spike window. Because `penna-core`, `penna-editor`, `penna-render`, and `penna-fs` forbid GUI dependencies, switching UI backends affects only `penna-app`. *(Phase 0 Spike A validated and adopted **Iced 0.14.0**.)*

---

## 3. ADR-02: Markdown Parser (`pulldown-cmark` vs `comrak`)

### Candidate Matrix

| Criterion | **`pulldown-cmark`** | **`comrak`** |
| :--- | :--- | :--- |
| **Architecture** | Pull parser (`Event` stream, zero-copy bias) | Full heap AST (`cmark-gfm` port) |
| **GFM Compliance** | CommonMark + GFM tables, strikethrough, task lists, footnotes | Full GitHub `cmark-gfm` parity |
| **Source Byte Offsets** | **Exact `(Event, Range<usize>)` via `.into_offset_iter()`** | `SourcePos` (line/column) |
| **Surgical Edits** | **Excellent** (replace exact byte slices without re-serializing) | Re-serializing AST normalizes whitespace/indentation |
| **Speed & Memory** | Very fast, minimal allocations | Higher AST allocation overhead |

### Decision: **`pulldown-cmark`** + Lightweight **`DocumentIr` (`penna-core`)**

- Storing `Range<usize>` byte offsets from `.into_offset_iter()` on every IR node enables:
  1. **`O(log N)` bidirectional scroll sync** via binary search between editor line byte offsets and preview blocks.
  2. **Lossless Reader Mode checkbox toggles**, replacing only the exact 3-byte `[ ]` <-> `[x]` slice while preserving `CRLF`/`LF` and indentation.
  3. Clean promotion of extensions (GitHub Alerts `[!NOTE]`, `carousel` slide fences, YAML Frontmatter) into first-class IR variants.

---

## 4. ADR-03: Text Buffer & Editor Engine (`ropey`)

- **Candidates:** `String`, `GapBuffer`, **`ropey`** (B-Tree rope).
- **Decision:** **`ropey`**
  - Native UTF-8 with `O(log N)` conversions across bytes, Unicode scalar chars, and lines.
  - Predictable insertion/deletion costs on 10,000+ line files and `O(1)` cloning for background parse snapshots.

---

## 5. ADR-04: Code Syntax Highlighting (`syntect` vs `tree-sitter`)

- **Candidates:** **`syntect`** (pure Rust, TextMate grammars) vs `tree-sitter` (C parser bindings).
- **Decision:** **`syntect`** in `v1.0`, abstracted behind `trait SyntaxHighlighter` in `penna-render`.
  - Compiles in 100% pure Rust with bundled syntax sets and light/dark themes (`InspiredGitHub`, `base16-ocean`).
  - Allows future opt-in `tree-sitter` support (`v1.5+`) behind a Cargo feature flag without touching `penna-app` or `penna-core`.

---

## 6. ADR-05: Pure-Rust Mermaid & LaTeX Rendering

To avoid Node.js, Puppeteer, or external CLI binaries, Penna unifies rich asset rendering behind **"Source Text -> SVG Generation -> `resvg`/`tiny-skia` Rasterization -> LRU Texture Cache"**:

### 6.1 Mermaid Diagrams: `mermaid-rs-renderer`
- Eliminates ~300 MB RAM and multi-second startup overhead from `mermaid-cli` by laying out graphs (Sugiyama/Dagre, sequence, state, ER, class, pie, XY chart) directly in Rust in milliseconds.
- Injects Light/Dark theme palettes into generated SVGs and safely validates headers/structure before falling back to a warning badge + raw source block on invalid syntax.

### 6.2 LaTeX Math: `latex-rust`
- Implements TeX box layout in pure Rust to generate crisp SVGs for fractions, roots, integrals, matrices, and Greek symbols.
- Guarded against currency false positives (`$100`, `\$50`, `$ 200`) inside `penna-core` and degrades safely without panics on malformed formulas.

---

## 7. ADR-06: Supporting Infrastructure Crates

| Role | Selected Crate | Rationale |
| :--- | :--- | :--- |
| **SVG Parsing & Rasterization** | `usvg` + `resvg` + `tiny-skia` | Standards-compliant pure-Rust SVG rendering with HiDPI scaling (`scale_factor`) into RGBA buffers |
| **Image Decoding** | `image` | Pure-Rust PNG, JPEG, WEBP, and GIF decoding + downsampling |
| **File Watching** | `notify` + `notify-debouncer-mini` | Low-latency Windows `ReadDirectoryChangesW` change monitoring |
| **Atomic Writes & Hashing** | `tempfile` + `blake3` | Same-directory atomic file replacement + fast self-write echo detection |
| **Native OS Dialogs** | `rfd` | Native Windows/macOS/Linux Open File, Open Folder, and Save As dialogs |
| **Config Serialization** | `serde` + `toml` + `directories` | Portable / `%APPDATA%\Penna\config.toml` persistence |
| **OS Locale Detection** | `sys-locale` | Lightweight zero-unsafe OS BCP-47 locale lookup (`en` / `ko` / `ja` / `zh-CN`) |
| **Logging & Errors** | `tracing-subscriber` + `thiserror` | Typed error boundaries (`thiserror`) across domain crates and app-level diagnostics |
| **HTML / PDF Export** | `penna-render` (`export_html`, `export_pdf`) | Standalone HTML5 + pure-Rust paginated PDF 1.4 export |

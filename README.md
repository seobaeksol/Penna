<div align="center">
  <img src="assets/icons/penna.svg" alt="Penna Icon" width="88" height="88" />
  <h1>Penna</h1>
  <p><strong>100% Pure-Rust Native Markdown Viewer &amp; Editor for Windows (Zero WebView · Zero Electron)</strong></p>
  <p>A featherweight, responsive native Markdown workspace built without Chromium or Node.js.</p>

  <p>
    <a href="https://github.com/seobaeksol/Penna/releases/latest"><img src="https://img.shields.io/github/v/release/seobaeksol/Penna?label=release&color=2563eb" alt="Latest Release" /></a>
    <a href="https://github.com/seobaeksol/Penna/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seobaeksol/Penna/ci.yml?branch=main&label=CI" alt="CI Status" /></a>
    <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License" /></a>
    <img src="https://img.shields.io/badge/rust-1.98%2B-orange.svg" alt="Rust 1.98+" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6.svg" alt="Windows x64" />
  </p>

  <p>
    <strong>English</strong> ·
    <a href="docs/i18n/README.ko.md">한국어</a> ·
    <a href="docs/i18n/README.ja.md">日本語</a> ·
    <a href="docs/i18n/README.zh-CN.md">简体中文</a>
  </p>
</div>

<p align="center">
  <img src="docs/images/penna-workspace-dark.png" alt="Penna Compact Workspace View" width="90%" />
</p>

---

**Penna** (Latin for *feather / quill*) is a high-performance Markdown viewer and editor compiled to a **single native binary (`~20 MiB`)** with zero Electron, zero WebView, and zero Node.js runtime dependencies.  
Read and author PRDs, technical specifications, and notes while automatically reflecting real-time edits from external AI coding agents without write conflicts.

---

## Download & Installation (Windows x64)

Choose your preferred distribution package from [GitHub Releases](https://github.com/seobaeksol/Penna/releases/latest):

| Package | Filename | Best For |
| :--- | :--- | :--- |
| **Windows Installer** *(Recommended)* | `Penna-1.1.0-Setup-x64.exe` | Inno Setup 7 wizard (English / Korean / Japanese / Simplified Chinese), `.md` / `.markdown` file associations, Start Menu shortcut, optional `PATH` registration, clean uninstall (`%APPDATA%\Penna\config.toml`) |
| **Portable ZIP** *(No Install)* | `Penna-1.1.0-Portable-x64.zip` | Extract and launch `penna.exe` anywhere. Includes a `penna.portable` marker so `config.toml` and custom `fonts\` remain self-contained inside the folder |

### Checksum Verification (`SHA256SUMS.txt`)

```powershell
Get-FileHash .\Penna-1.1.0-Setup-x64.exe -Algorithm SHA256
Get-FileHash .\Penna-1.1.0-Portable-x64.zip -Algorithm SHA256
```

---

## Key Features

- **100% Pure Rust & GPU-Accelerated UI:** Built on `iced 0.14.0` (`wgpu` / `tiny-skia`) in a `< 25 MiB` standalone Windows binary (`< 150 ms` cold start target).
- **Rich Markdown Rendering:**
  - **GFM** (aligned tables, nested task lists, footnotes, strikethrough) + **YAML Frontmatter**
  - **GitHub Alerts** (`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`)
  - **LaTeX Math** (`latex-rust` -> SVG -> `tiny-skia`) with currency (`$100`) false-positive guards
  - **Mermaid Diagrams** (`mermaid-rs-renderer`: Flowchart, Sequence, State, Class, ER, XY Chart, Pie) with safe fallback badges on invalid syntax
  - **Antigravity Carousel** (`carousel` slide blocks), **`syntect` syntax highlighting**, and **local image Lightbox**
- **Three Modes + CJK Typography & Korean IME:**
  - **Reader Mode:** Surgical 3-byte task checkbox toggle (`[ ]` <-> `[x]`) preserving exact indentation, whitespace, and `CRLF`/`LF` line endings.
  - **Split Mode:** `ropey`-backed editor with slash-command snippets and live preview.
  - **Live Hybrid Mode:** Click-to-edit inline blocks with Markdown table row/column/format helpers.
- **Automatic OS Locale UI (`en` / `ko` / `ja` / `zh-CN`):**
  - Automatically follows your OS language (falling back to English if unsupported) or lets you switch anytime in `Settings -> Appearance`.
- **Modern Workspace UX:**
  - VS Code / Zed style **Compact borderless titlebar** by default (switchable to **Native OS** in Settings)
  - **External change watcher (`notify` + `blake3`):** Ignores self-writes and surfaces non-destructive reload or conflict banners
  - **One-Click Export:** Standalone **HTML5** and multi-page **A4 PDF** export

<p align="center">
  <img src="docs/images/penna-rich-markdown-dark.png" alt="Rich Markdown Alerts Rendering" width="48%" />
  <img src="docs/images/penna-settings-dark.png" alt="Settings Modal" width="48%" />
</p>

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+O` / `Ctrl+Shift+O` | Open File / Open Workspace Folder |
| `Ctrl+P` | Quick Open (fuzzy workspace file search) |
| `Ctrl+N` / `Ctrl+Shift+T` | New Tab / Reopen Closed Tab |
| `Ctrl+E` | Toggle Reader / Split Mode |
| `Ctrl+S` / `Ctrl+Shift+S` | Save / Save As |
| `Ctrl+F` / `Ctrl+H` | Find / Replace |
| `Ctrl+B` / `Ctrl+Shift+L` | Toggle Files Sidebar / Outline TOC |
| `Ctrl+,` | Open Settings |

---

## Bundled Fonts (SIL OFL 1.1) & Custom Fonts

- **Default Prose:** `Pretendard` (presets: `Wanted Sans`, `SUIT`, `Gowun Batang`, `System`)
- **Default Monospace:** `JetBrains Mono` (presets: `D2Coding`, `System`)
- **Custom Fonts:** Place `.ttf`/`.otf` files inside `%APPDATA%\Penna\fonts\` (Installed) or `fonts\` beside `penna.exe` (Portable) and set the family name under `Settings -> Typography`.

---

## Architecture & Building from Source

Penna enforces a strict **5-crate unidirectional architecture** (`TECH-02`) with `#![forbid(unsafe_code)]` across all domain crates:

| Crate | Responsibility |
| :--- | :--- |
| `penna-core` | `DocumentIr`, `pulldown-cmark` parser, Alerts/Carousel/Frontmatter/TOC, byte-span surgical edits |
| `penna-editor` | `ropey` text buffer, Undo/Redo, table helpers, slash commands, search & replace |
| `penna-render` | `syntect`, pure-Rust Mermaid/LaTeX -> SVG -> `tiny-skia` rasterization, `128 MB` LRU cache, HTML/PDF export |
| `penna-fs` | Atomic writes (`tempfile`), `notify` + `blake3` watcher, Portable/AppData `config.toml`, workspace scanning |
| `penna-app` | `iced 0.14.0` GPU UI shell, Compact titlebar, multi-tab workspace, `rfd` native dialogs, runtime i18n |

### Build & Verification Commands (Windows PowerShell)

```powershell
# Check Rust toolchain, Git, and Windows SDK
.\scripts\cargo-msvc.cmd check-env

# Run fmt check, Clippy (-D warnings), all tests, cargo doc, and TECH-02 boundary guards
.\scripts\cargo-msvc.cmd verify

# Capture headless UI snapshots (19 views under target/ui-captures)
.\scripts\cargo-msvc.cmd ui-capture

# Build release binary + Windows Installer (.exe) + Portable ZIP (.zip) + SHA256SUMS.txt
.\scripts\cargo-msvc.cmd dist
```

---

## Specification Index

| Area | Doc ID | Document |
| :--- | :--- | :--- |
| Product Vision | `PRD-01` | [01-product-overview.md](docs/prd/01-product-overview.md) |
| Functional Spec | `PRD-02` | [02-functional-spec.md](docs/prd/02-functional-spec.md) |
| UX & Design Tokens | `PRD-03` | [03-ux-and-design-spec.md](docs/prd/03-ux-and-design-spec.md) |
| Visual Benchmark | `DESIGN-01` | [antigravity-visual-benchmark.md](docs/design/antigravity-visual-benchmark.md) |
| Tech Stack & ADRs | `TECH-01` | [01-tech-stack-evaluation.md](docs/tech/01-tech-stack-evaluation.md) |
| System Architecture | `TECH-02` | [02-system-architecture.md](docs/tech/02-system-architecture.md) |
| Roadmap | `TECH-03` | [03-implementation-roadmap.md](docs/tech/03-implementation-roadmap.md) |

---

## Contributing & License

- Contributing Guide: [CONTRIBUTING.md](CONTRIBUTING.md)
- Changelog: [CHANGELOG.md](CHANGELOG.md)
- Security Policy: [SECURITY.md](SECURITY.md)
- License: Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Bundled fonts follow their SIL OFL 1.1 licenses under `assets/fonts/`.

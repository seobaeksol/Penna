# Changelog

All notable changes to **Penna** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.0] - 2026-12-18

### Added
- Automatic OS system locale detection (`sys-locale`) supporting English (`en`), Korean (`ko`), Japanese (`ja`), and Simplified Chinese (`zh-CN`), with English fallback for unsupported locales and a manual `Language` selector (`System` / `English` / `한국어` / `日本語` / `简体中文`) under `Settings -> Appearance` persisted via `LanguageSetting` in `config.toml`.
- Localized entry points (`README.md` in English primary plus `docs/i18n/README.{ko,ja,zh-CN}.md`) and 4-language Inno Setup 7 installer (`english`, `korean`, `japanese`, `chinesesimplified`).

### Changed
- Standardized repository community docs (`CONTRIBUTING.md`, `SECURITY.md`, GitHub issue/PR templates) and internal `PRD` / `TECH` / `DESIGN` specifications to English as the single source of truth.
- Fixed Rust `1.100.1` `clippy::assert_is_empty` and Cargo manifest warnings in workspace configuration and tests.

## [1.0.0] - 2026-12-18

### Added

#### Rendering Engine (`penna-core` & `penna-render`)
- Pure-Rust Markdown IR parser built on `pulldown-cmark` preserving UTF-8 byte spans (`source_span: Range<usize>`) for every node.
- Rich block rendering: GFM tables with column alignment, nested task lists, footnotes, YAML Frontmatter metadata cards, 5 GitHub Alerts (`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`), and Antigravity `carousel` slide blocks.
- Pure-Rust LaTeX math typesetting (`latex-rust` -> SVG -> `tiny-skia`) with currency symbol (`$100` / `$ 200`) false-positive guards and bracket block math (`\[...\]`).
- Pure-Rust Mermaid diagram rendering (`mermaid-rs-renderer` -> `resvg`/`tiny-skia`) covering Flowchart, Sequence, State, Class, ER, XY Chart, and Pie diagrams with graceful fallback badges on invalid syntax.
- `syntect` syntax highlighting, local image decoding with Lightbox modal preview, background `RenderWorkerPool`, and `128 MB` `lru` asset caching.
- Standalone HTML5 and multi-page A4 PDF 1.4 document export.

#### Editor, File Watching & Korean IME (`penna-editor` & `penna-fs`)
- `ropey`-backed text buffer with transaction Undo/Redo coalescing, smart list/quote continuation, slash-command snippets, Markdown table helpers (add row/column, format), and 3-byte surgical checkbox toggles (`[ ]` <-> `[x]`) preserving `CRLF`/`LF` line endings.
- Windows DirectWrite font shaping and Korean 2-beolsik IME preedit composition guard (`ㄱ -> 가 -> 각`) tested via Phase 0 Spike A.
- Atomic file writes (`tempfile`) and `notify` + `blake3` external change watcher that suppresses self-writes and opens a non-destructive conflict banner (`Reload from Disk` / `Keep My Edits`) when dirty.
- Dual-mode configuration resolution (`config.toml`): **Portable mode** (triggered automatically when `penna.portable` sits beside `penna.exe`, storing `config.toml` and `fonts/` locally) and **Installed mode** (`%APPDATA%\Penna\`).

#### Desktop UI & Workspace (`penna-app`)
- Native GPU-accelerated shell (`iced 0.14.0` / `wgpu` + `tiny-skia`) with Reader, Split, and Live Hybrid modes.
- VS Code / Zed style **Compact borderless titlebar** (with Windows 11 rounded corners, shadow, drag move, double-click maximize, 4px edge/corner resize handles, and `─ □ ×` window controls) plus live **Native OS titlebar** toggle.
- Multi-tab strip with **Hidden** (Option B) scrollbar by default, vertical-wheel horizontal scrolling, middle-click close, pinned `+` new-tab button, and `"..."` open-tabs overflow popover.
- Dedicated 2-pane **Settings** modal (`Ctrl+,`) covering Appearance, Typography, Editor & Layout, and Workspace options.
- Interactive bottom status bar with left `☰` **Hamburger menu**, cursor/word metrics, clickable `Width` preset selector (`Narrow` / `Medium` / `Wide` / `Full`), separated clickable `Dark`/`Light` theme toggle, and persistent version indicator.
- Native OS Open File (`Ctrl+O`), Open Workspace Folder (`Ctrl+Shift+O`), Save As (`Ctrl+Shift+S`), and Export Save As dialogs (`rfd`), folder & `.md`/image drag-and-drop, collapsible workspace file tree, `Ctrl+P` Quick Open fuzzy modal, Start/Welcome screen with recent history, and unsaved-changes close confirmation modal.

#### Typography & Packaging
- Bundled SIL OFL 1.1 fonts: `Pretendard` (default prose), `Wanted Sans`, `SUIT`, `Gowun Batang`, `JetBrains Mono` (default code), and `D2Coding`, plus user drop-in custom font loading.
- Custom vector `penna.svg` and multi-resolution `penna.ico` (`16/32/48/256px`), PE `VersionInfo`, and `windows_subsystem = "windows"` GUI binary (`< 25 MiB` budget).
- Dual Windows x64 distribution built via `cargo dist`:
  - **Installer:** `Penna-1.0.0-Setup-x64.exe` (Inno Setup 7.1.1 native x64 installer with English/Korean UI, dynamic Windows 11 light/dark theme, `.md`/`.markdown` associations, Open With capability, and optional `PATH` registration).
  - **Portable ZIP:** `Penna-1.0.0-Portable-x64.zip` (self-contained folder with `penna.portable`, bundled fonts, and optional `register-md-assoc.ps1`).
  - Verified `SHA256SUMS.txt` checksums for all release artifacts.

[Unreleased]: https://github.com/seobaeksol/Penna/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/seobaeksol/Penna/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/seobaeksol/Penna/releases/tag/v1.0.0

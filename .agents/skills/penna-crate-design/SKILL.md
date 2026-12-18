---
name: penna-crate-design
description: >-
  Implementation checklist for Penna's core data models and pipelines: DocumentIr
  with byte spans, 3-byte surgical checkbox toggles, RenderAssetKey LRU caching,
  notify + blake3 external-change handling, and PRD-03 Light/Dark design tokens.
  Use when implementing features in penna-core, penna-editor, penna-render,
  penna-fs, or penna-app.
---

# Penna Crate Design & Implementation Checklist

Use this checklist when implementing modules across the 5 workspace crates to preserve invariants from `docs/tech/02-system-architecture.md` and `docs/prd/03-ux-and-design-spec.md`.

## 1. `penna-core` (`DocumentIr` & Surgical Edits)

- **Byte Spans (`source_span: Range<usize>`):** Every `BlockNode`, `Frontmatter`, `TocItem`, and `ListItem.checkbox_span` must store exact UTF-8 byte offsets from `pulldown-cmark::Parser::new_ext(...).into_offset_iter()`.
- **Stable Block IDs (`BlockNode.id: u64`):** Derive deterministic hashes from block kind/content + occurrence ordinal so incremental UI diffing and cache lookups remain stable across unrelated edits.
- **Extended Syntax Promotion:**
  - YAML Frontmatter (`--- ... ---`) at byte offset `0` -> `Frontmatter`.
  - Blockquotes starting with `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]` (case-insensitive) -> `BlockKind::Alert`.
  - Fenced `mermaid` blocks -> `BlockKind::MermaidBlock`.
  - 4+ backtick `carousel` blocks split on `<!-- slide -->` -> `BlockKind::Carousel`, recursively parsing each slide into `Vec<BlockNode>`.
  - Math blocks (`$$...$$`, `\[...\]`) and inline math (`$...$`, `\(...\)`) with currency false-positive guards (`$100`, `\$50`, `$ 200` stay plain text).
- **Surgical Checkbox Toggle:** Replace only the exact 3-byte slice (`"[ ]"` <-> `"[x]"`) at `checkbox_span`. Validate the slice bytes first; never re-serialize the whole document and never alter `CRLF`/`LF` or surrounding whitespace.

## 2. `penna-editor` (`ropey` Buffer & Transactions)

- Keep `ropey::Rope` as the single source of truth for editable text; use `O(1)` `Rope::clone()` to send immutable snapshots to background parsing.
- Group typing into word/pause Undo/Redo transactions; convert line <-> byte offsets with `Rope::line_to_byte` / `Rope::byte_to_line` for `O(log N)` Split Mode scroll sync.
- Respect `is_composing` for Korean IME: never trigger `/` slash-command popovers or destructive auto-pairs mid-composition.

## 3. `penna-render` (Async Worker Pool & LRU Cache)

- Key rasterized assets with `RenderAssetKey`: `(kind, content_hash, theme_variant, scale_x100, max_width_px)`.
- Enforce the `128 MB` total RGBA memory ceiling via LRU eviction.
- Downsample large local images (`PNG`, `JPEG`, `WEBP`, `GIF`) to `max_width_px * scale_factor` on worker threads; load full resolution only on lightbox open.
- Never panic on invalid Mermaid, LaTeX, or corrupt images: return structured fallback metadata so `penna-app` renders the raw source + warning badge.
- Support pure-Rust standalone HTML5 and multi-page A4 PDF export.

## 4. `penna-fs` (Atomic Save, External File Watching & Portable Config)

- **Atomic Write:** Write to a `tempfile::NamedTempFile` in the target file's directory, flush/sync, compute `blake3` hash, record `last_self_write_hash`, and `persist()` over the target path.
- **File Watcher (`notify` + `200ms` debounce):** Hash disk contents with `blake3`; ignore events matching `last_self_write_hash`. Otherwise:
  - Clean buffer -> reload preserving scroll ratio/anchor.
  - Dirty buffer -> trigger sticky conflict banner without overwriting user edits.
- **Portable Mode & Language Config:** When `penna.portable` exists next to `penna.exe`, resolve `config.toml` and custom `fonts/` under `<exe_dir>` instead of `%APPDATA%\Penna\`. Persist `LanguageSetting` (`System` / `En` / `Ko` / `Ja` / `ZhCn`).

## 5. `penna-app` (`PRD-03` & `DESIGN-01` Design Tokens, Fonts & i18n)

Use exact tokens from `docs/prd/03-ux-and-design-spec.md`, `docs/design/antigravity-visual-benchmark.md`, and `crates/penna-app/src/theme.rs`:
- `bg.canvas`: Light `#FFFFFF` / Dark `#0B0D10`
- `bg.surface`: Light `#F6F8FA` / Dark `#14161A`
- `bg.elevated`: Light `#FFFFFF` / Dark `#1C2026`
- `bg.code`: Light `#F3F5F8` / Dark `#111318`
- `bg.code_pill`: Light `#EEF1F5` / Dark `#181C24` (`fg.code_pill`: Light `#24292F` / Dark `#93B4E8`)
- `border.subtle`: Light `#E5E7EB` / Dark `#20242C`
- `text.primary`: Light `#1F2328` / Dark `#E6EDF3`
- `text.secondary`: Light `#57606A` / Dark `#9CA3AF`
- `text.muted`: Light `#8B949E` / Dark `#6B7280`
- `accent.primary`: Light `#2563EB` / Dark `#60A5FA`
- **Borderless `DESIGN-01` Surfaces:** Dark Alerts use `Color::TRANSPARENT` tint with a `3.5px` left accent bar (no outer card frame); YAML Frontmatter, Display Math, and Carousel blocks avoid heavy boxed frames.
- **Typography & Width Presets:** Readable prose widths: `Narrow 640px`, `Medium 780px` (default), `Wide 960px`, `Full`; body `16px`, line-height `1.7`, `4px` spacing grid. Bundled font defaults: `Pretendard` (prose) and `JetBrains Mono` (mono).
- **UI Localization (`i18n`):** Never hardcode user-visible strings in `penna-app` — add every label to `UiStrings` (`EN`, `KO`, `JA`, `ZH_CN`) in `crates/penna-app/src/i18n.rs`.

# Implementation Roadmap & Kickoff Guide

| Field | Value |
| :--- | :--- |
| **Document ID** | `TECH-03` |
| **Version** | `v1.0` |
| **Date** | `2026-12-17` (updated `2026-12-18`) |
| **Status** | `v1.0.0 Implemented` |

---

## 1. Milestone Overview

```mermaid
flowchart LR
    P0["Phase 0 (1 wk) - Technical Spikes & Workspace Bootstrap"] --> Gate{"Go / No-Go Gate"}
    Gate -->|"GPUI passes"| P1["Phase 1 (2-3 wks) - Core IR & Reader Mode (v0.1)"]
    Gate -->|"IME blocker -> Iced"| P1
    P1 --> P2["Phase 2 (2-3 wks) - Split Editor & UX (v0.2)"]
    P2 --> P3["Phase 3 (3-4 wks) - Workspace / Live / Export (v1.0)"]
    P3 --> P4["Phase 4 (Ongoing) - macOS/Linux & Inline Comments (v1.5+)"]
```

| Phase | Est. Duration | Target Release | Key Deliverables |
| :--- | :--- | :--- | :--- |
| **Phase 0** | 1 week | `Bootstrap` | Cargo workspace skeleton, Windows/Korean IME GUI spike, pure-Rust Mermaid/LaTeX SVG PoC |
| **Phase 1** | 2–3 weeks | `v0.1-alpha` | Full `penna-core` IR, Reader Mode viewer, syntax/math/diagram/Carousel/Alerts, TOC, themes, auto-reload |
| **Phase 2** | 2–3 weeks | `v0.2-mvp` | `penna-editor` (`ropey` + Undo/Redo), Split Mode, scroll sync, snippets, slash commands, image drop, atomic save, Find/Replace |
| **Phase 3** | 3–4 weeks | `v1.0` | Workspace tree, multi-tabs, `Ctrl+P` Quick Open, Live Hybrid Mode, table helpers, HTML/PDF export, Windows Installer & Portable ZIP |
| **Phase 4** | Ongoing | `v1.5+` | macOS/Linux packages, optional `tree-sitter`, custom theme presets, inline comments |

---

## 2. Phase Checklists & Definition of Done (DoD)

### Phase 0: Technical Spikes & Workspace Bootstrap (1 Week)
> [!IMPORTANT]
> Validate **Windows Korean IME composition** and **pure-Rust math/diagram rendering quality** before building full application features.

- [x] Initialize root `Cargo.toml` and 5-crate workspace (`penna-core`, `penna-editor`, `penna-render`, `penna-fs`, `penna-app`)
- [x] **Spike A (GUI & Korean IME on Windows):** Verify Win32 windowing, DirectWrite Latin/CJK/monospace font shaping, and **Korean 2-beolsik IME preedit (`ㄱ -> 가 -> 각`)** caret accuracy
- [x] **Spike B (Pure-Rust Rich Render):** Render sample Mermaid flowcharts and LaTeX formulas cleanly to RGBA via `mermaid-rs-renderer`, `latex-rust`, `resvg`, and `tiny-skia`
- [x] **Go / No-Go Decision:** Per `ADR-01` fallback rules, evaluate Windows IME & MSVC compatibility and finalize the UI shell crate (`iced 0.14.0` adopted cleanly)
- **DoD:** Korean preedit and sample Mermaid/LaTeX images render cleanly without crashes within the `< 150 ms` cold-start budget.

### Phase 1: Core Parser & Reader Mode MVP (`v0.1-alpha`, 2–3 Weeks)
- [x] `penna-core`: `pulldown-cmark` `DocumentIr` parser (GFM + YAML Frontmatter + 5 GitHub Alerts + `carousel` + TOC)
- [x] `penna-core`: `toggle_checkbox_in_place()` 3-byte surgical toggle and unit tests
- [x] `penna-render`: `syntect` highlighter + async Mermaid/LaTeX/image worker pool + `128 MB` LRU cache
- [x] `penna-fs`: `notify` external change watcher with `last_self_write_hash` suppression
- [x] `penna-app`: Reader Mode UI (Light/Dark theme, Outline TOC, code Copy button, Carousel controls, Lightbox modal, CLI `penna <file.md>`)
- **DoD:** All 7 specification documents (`README.md`, `docs/prd/*`, `docs/tech/*`) parse cleanly as golden fixtures and scroll smoothly at `>= 60 FPS`.

### Phase 2: Split Mode Editor & Editing UX (`v0.2-mvp`, 2–3 Weeks)
- [x] `penna-editor`: `ropey` text buffer, selection state, and coalesced Undo/Redo history
- [x] `penna-editor`: Smart list/quote continuation, `Tab`/`Shift+Tab` indent/outdent, `Ctrl+B`/`I`/`K` inline wrapping
- [x] `penna-app`: Split View with bidirectional scroll sync
- [x] `penna-app`: Snippet toolbar, `/` slash-menu guard, drag-and-drop `./assets/` image saving
- [x] `penna-app`: `Ctrl+S` atomic save, conflict resolution banner, Find & Replace (`Ctrl+F` / `Ctrl+H`)
- **DoD:** Users can author and save rich Markdown documents (headings, tables, Alerts, math, diagrams, images) via toolbar/slash snippets without memorizing raw syntax.

### Phase 3: Workspace, Live Hybrid Mode & Export (`v1.0`, 3–4 Weeks)
- [x] Collapsible Workspace tree sidebar + multi-tab strip + `Ctrl+P` Quick Open modal
- [x] Live Hybrid Mode (click-to-edit inline blocks with commit/cancel)
- [x] Inline Markdown table helpers (`+ Row`, `+ Col`, `Format`)
- [x] Standalone HTML5 export + pure-Rust multi-page A4 PDF export
- [x] Release binary size optimization (`< 25 MB`), Windows Inno Setup 7 installer (`packaging/windows/penna.iss`), Portable ZIP, and `.md` association script (`register-md-assoc.ps1`)
- **DoD:** Meets all KPI targets (`< 150 ms` cold start, `< 50 MB` idle RAM, `< 25 MB` binary, `< 16 ms` key latency) and passes clean Windows installation/portable verification.

---

## 3. Technical Risk & Mitigation Matrix

| ID | Risk | Likelihood | Impact | Mitigation Strategy |
| :--- | :--- | :---: | :---: | :--- |
| **R1** | **Windows Korean IME Preedit Bugs** | Medium | **High** | Validate in Phase 0 Spike A; maintain `ADR-01` UI isolation so swapping UI frameworks never alters domain crates |
| **R2** | **Pure-Rust Mermaid / LaTeX Coverage Limits** | High | Medium | Document supported diagram types explicitly and fall back safely to warning badge + raw source code on unsupported syntax |
| **R3** | **Large Document (10,000+ Line) Scroll Stutter** | Medium | High | Block virtualization (`+-800px`), `50–80 ms` debounced parsing, and background worker rasterization keep UI thread unblocked |
| **R4** | **Pure-Rust PDF Layout Quality** | Medium | Medium | Isolate HTML/PDF export in `penna-render` for `v1.0` with dedicated `kitchen-sink.md` export integration tests |
| **R5** | **Missing CJK / Math Fonts Across Systems** | Medium | Medium | Bundle SIL OFL 1.1 CJK + monospace fonts under `assets/fonts/` with Windows DirectWrite fallbacks |
| **R6** | **Upstream GUI API Churn** | Medium | Medium | Pin `Cargo.lock` and keep GUI dependencies strictly confined inside `penna-app` |

---

## 4. Initial Workspace Blueprint

Initialize the root `Cargo.toml` following the 5-crate workspace layout:

```toml
[workspace]
resolver = "2"
members = [
    "crates/penna-core",
    "crates/penna-editor",
    "crates/penna-render",
    "crates/penna-fs",
    "crates/penna-app",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT OR Apache-2.0"
authors = ["Penna Contributors"]

[workspace.dependencies]
pulldown-cmark = "0.13"
ropey = "1.6"
syntect = "5.3"
resvg = "0.51"
usvg = "0.51"
tiny-skia = "0.12"
image = "0.25"
notify = "9.0"
notify-debouncer-mini = "0.8"
tempfile = "3.27"
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
thiserror = "2.0"
```

> [!TIP]
> **First Living Golden Fixture Set:** The repository `README.md` together with `docs/prd/*.md` and `docs/tech/*.md` exercise GFM tables, GitHub Alerts, Mermaid `flowchart`/`sequenceDiagram`/`stateDiagram-v2`, code blocks, and inline math—serving directly as living integration fixtures under `crates/penna-core/tests/golden_fixtures.rs`.

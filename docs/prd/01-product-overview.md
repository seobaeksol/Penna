# Product Overview & Vision

| Field | Value |
| :--- | :--- |
| **Document ID** | `PRD-01` |
| **Version** | `v1.0` |
| **Date** | `2026-12-17` |
| **Status** | `Ready for Kickoff` |

---

## 1. Background & Problem Statement

### 1.1 Why Build a New Markdown Tool Now?

As AI coding agents and spec-driven workflows have become standard engineering practice, Markdown (`.md`) has evolved beyond quick notes into the **universal format for implementation plans, technical specs, architecture diagrams, and experiment reports**. However, opening and editing Markdown files on the desktop still runs into three practical limitations:

1. **Bloated Browser-Runtime Apps:** Popular tools such as Obsidian, MarkText, Typora, and VS Code all run on Electron (Chromium + Node.js). Even opening a single short file consumes hundreds of megabytes of RAM and incurs noticeable cold-start latency.
2. **Fragmented Rich Markdown Support:** Modern specs go well beyond plain CommonMark, using **GitHub Alerts** (`> [!NOTE]`, `> [!WARNING]`), **Mermaid diagrams**, **LaTeX math**, **syntax-highlighted code blocks**, and **slide carousels**. Lightweight viewers often leave these blocks as raw fenced text, harming readability.
3. **Disconnected Reading and Editing:** Opening `.md` files from a terminal or file explorer forces a false choice between tools that render nicely (but cannot edit) and raw editors/IDEs that expose noisy syntax while reading.

### 1.2 Inspiration from the Antigravity Viewer

Google Antigravity's artifact viewer demonstrated how pleasant Markdown can look when paired with generous whitespace, clear typographic hierarchy, semantic GitHub Alerts, clean tables and code cards, and integrated Mermaid/math/carousel blocks. **Penna** brings that visual polish and rich-syntax fidelity into a **100% pure-Rust native desktop application with zero browser overhead**, combined with **effortless editing workflows**.

---

## 2. Product Vision & Core Values

> **"Whether opening a single note or a 10,000-line specification, a pure-Rust Markdown studio that launches in 0.1s, reads like an editorial book, and edits as naturally as lifting a pen."**

| Core Value | Description |
| :--- | :--- |
| **Editorial Readability** | Antigravity-grade line height, readable column width (`max-width`), calm visual hierarchy, and native rich components (Alerts, Mermaid, LaTeX math, Carousel). |
| **Frictionless Editing** | Keyboard shortcuts and fast source editing for power users, alongside formatting toolbars, slash commands (`/alert`, `/mermaid`, `/table`), and direct checkbox toggles for quick edits. |
| **Zero-Bloat Native Performance** | Pure Rust and GPU-accelerated UI without WebView or Electron, delivering fast startup, smooth scrolling, and low memory usage. |
| **Local-First Privacy** | Runs 100% offline directly over the user's local filesystem with no accounts, forced cloud sync, or external telemetry. |

---

## 3. Goals & Non-Goals

### 3.1 Goals (In-Scope)
- Render GFM + GitHub Alerts + LaTeX math + Mermaid diagrams + Antigravity-style Carousels through a **100% pure-Rust pipeline**.
- Provide a smooth 3-mode workflow: **Reader Mode** (distraction-free reading + surgical checkbox toggles), **Split Mode** (source editor + live preview), and **Live Hybrid Mode** (`v1.0` inline block editing).
- Detect external modifications from AI agents, Git, or other editors immediately and reload or resolve conflicts safely.
- Ship a single Windows native binary with smooth CJK typography and Korean 2-beolsik IME preedit composition.

### 3.2 Non-Goals (Out-of-Scope)
> [!IMPORTANT]
> To prevent scope creep, the following items are explicitly excluded from MVP and `v1.0`:
- **Custom Cloud Sync Server / Accounts:** Users keep existing folder-sync workflows (Git, OneDrive, iCloud, etc.).
- **Real-Time Multi-User Collaboration (CRDT/OT):** Google Docs-style multiplayer editing is out of scope.
- **Notion-Style Block Databases:** Penna focuses on a **file-centric Markdown experience** rather than relational databases, kanban boards, or calendar views.
- **Third-Party JS/WASM Plugin Marketplace:** Early releases prioritize built-in quality, reliability, and binary footprint.
- **Embedded Audio/Video Players:** Static image formats (`PNG`, `JPEG`, `WEBP`, `GIF`, `SVG`) are the focus for initial releases.

---

## 4. Core User Personas

| Persona | Typical Scenario | Key Pain Point | Value Delivered by Penna |
| :--- | :--- | :--- | :--- |
| **P1. Developers & AI Agent Users** | Opens agent-generated `plan.md`, `walkthrough.md`, or `README.md` from Explorer or CLI (`penna doc.md`) to review specs and toggle checklists | VS Code previews feel heavy and cluttered; manually refreshing while an agent edits is tedious | `< 150 ms` launch, automatic external-change reload, one-click checkbox toggle, clean code & diagram rendering |
| **P2. Technical Writers & Engineers** | Authors long architecture specs and research notes mixing Mermaid flowcharts, LaTeX math, and GitHub Alerts | Needs web tools or heavy plugins to preview math/diagrams, and large files stutter while scrolling | Synchronized Split Mode, offline pure-Rust Mermaid/LaTeX previews, `60+ FPS` scrolling at 10,000+ lines |
| **P3. Knowledge Workers & Students** | Organizes meeting notes, lecture summaries, and personal task lists in clean Markdown files | Memorizing `#`, `**`, `> [!NOTE]`, and table syntax creates friction | Formatting toolbar, slash snippets (`/table`, `/alert`), drag-and-drop image saving, Reader/Live modes |

---

## 5. Competitive Landscape Matrix

| Dimension | Typora | Obsidian | MarkText | VS Code Preview | **Penna (Target)** |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Runtime Engine** | Electron + WKWebView/WebView | Electron (Chromium) | Electron (Chromium) | Electron (Chromium) | **Pure Rust + GPU Native** |
| **Cold Start** | ~600–1,000 ms | ~1,200–2,500 ms | ~1,000 ms+ | ~1,500 ms+ | **`< 150 ms`** |
| **Idle Memory** | ~150–250 MB | ~250–500 MB | ~200–350 MB | ~400 MB+ | **`< 50 MB`** |
| **Binary / Install Size** | ~90–120 MB | ~150 MB+ | ~100 MB+ | ~350 MB+ | **`< 25 MB`** |
| **Rich Syntax (Alerts/Mermaid/LaTeX)** | LaTeX/Mermaid (limited Alerts) | Supported (custom Callout syntax) | LaTeX/Mermaid | Requires extensions | **GFM + Alerts + Mermaid + LaTeX + Carousel built-in** |
| **Editing UX** | Live WYSIWYG | Live Preview + Source | WYSIWYG | Raw Source + Split | **Reader + Split + Live Hybrid** |
| **License / Pricing** | Commercial ($14.99) | Commercial (free personal) | Open source (stalled) | Open source (IDE-centric) | **Open Source (MIT / Apache-2.0)** |

---

## 6. Quantitative Success Metrics (KPI & Performance Budget)

All technology choices and architectural decisions are validated against the following **Performance Budget**:

| Metric | Target | Measurement Condition |
| :--- | :--- | :--- |
| **Cold Start Time** | `< 150 ms` | Opening a 50 KB `.md` file via CLI to first rendered frame (Windows 11, Release build) |
| **Idle Working Set Memory** | `< 50 MB` | Single medium document (1,000 lines, 3 images) open in Reader Mode |
| **Release Binary Size** | `< 25 MB` | Windows `x86_64` Release single executable (`penna.exe`, including bundled fonts/syntaxes) |
| **Large Document Scroll FPS** | `>= 60 FPS` (target `120 FPS`) | Continuous scrolling on 10,000 lines + 30 code blocks + 10 tables (`< 1%` frame drop) |
| **Keystroke-to-Paint Latency** | `< 16 ms` | Character input in Split Mode editor reflected on screen |
| **Preview Update Debounce** | `<= 80 ms` | Perceived delay after typing pauses before preview layout updates |
| **Mermaid / LaTeX Cache Hit** | `< 2 ms` | Revisiting or scrolling back over previously rasterized diagram/math blocks |

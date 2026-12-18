# Antigravity Visual Benchmark & Gap Analysis Specification (`DESIGN-01`)

| Field | Value |
| :--- | :--- |
| **Document ID** | `DESIGN-01` |
| **Version** | `v1.0` |
| **Date** | `2026-12-18` |
| **Reference Fixture** | [`tests/fixtures/kitchen-sink.md`](../../tests/fixtures/kitchen-sink.md) |
| **Reference Viewer** | Google Antigravity built-in Markdown viewer (Dark Mode) |
| **Cross-Check Tool** | `.\scripts\cargo-msvc.cmd ui-capture` -> `target\ui-captures\` |

> [!NOTE]
> This specification archives 4 canonical reference captures of [`tests/fixtures/kitchen-sink.md`](../../tests/fixtures/kitchen-sink.md) rendered inside Google Antigravity and serves as the single **Golden Visual Baseline** for comparing `penna-app` / `penna-render` output side by side.

---

## 1. Reference Image Index

Source screenshots are archived in document scroll order under [`docs/design/references/antigravity/kitchen-sink/`](references/antigravity/kitchen-sink/):

| ID | Archived File | Covered Sections (`kitchen-sink.md`) | Key Inspection Points | Matching `ui-capture` Output |
| :--- | :--- | :--- | :--- | :--- |
| `REF-01` | [01-frontmatter-headings-alerts.jpg](references/antigravity/kitchen-sink/01-frontmatter-headings-alerts.jpg) | YAML Frontmatter · `H1`–`H6` · `1. GitHub Alerts` (all 5 + lowercase + nested) | Borderless 2-column Frontmatter, non-underlined `H1`/`H2`, superscript footnotes (`1`), tintless Dark Alert left 3px bars | `01-reader-dark-top-wgpu.png`, `02-reader-dark-alerts-wgpu.png` |
| `REF-02` | [02-tables-tasks-code.png](references/antigravity/kitchen-sink/02-tables-tasks-code.png) | `2. GFM Tables` · `3. Task Lists & Blockquotes` · `4. Code Blocks` | Inner vertical + horizontal table grid, circular checkboxes + muted completed text, minimal icon `[Copy]` code cards | `03-reader-dark-table-tasks-wgpu.png`, `04-reader-dark-code-math-wgpu.png` |
| `REF-03` | [03-math-mermaid.png](references/antigravity/kitchen-sink/03-math-mermaid.png) | `5. LaTeX Math & Currency Guards` · `6. Mermaid` (Flowchart · Sequence · State top) | Inline math typesetting (italic + superscript), borderless centered display math, shrink-wrapped charcoal Mermaid cards, monochrome nodes & single-line labels | `04-reader-dark-code-math-wgpu.png`, `05-reader-dark-mermaid-wgpu.png` |
| `REF-04` | [04-mermaid-fallback-carousel-footnote.png](references/antigravity/kitchen-sink/04-mermaid-fallback-carousel-footnote.png) | `6. Mermaid` (State bottom · error fallback) · `7. Antigravity Carousel` · Footnotes | Syntax error `⚠️` banner + raw code card 2-tier fallback, borderless Carousel (`Previous` · `▬ • •` · `Next`), numbered footnote + `↩` return arrow | `06-reader-dark-carousel-wgpu.png` |

---

## 2. Reference Screenshot Gallery

### `REF-01` — Frontmatter · Headings (`H1`–`H6`) · GitHub Alerts

![REF-01: Frontmatter, Headings, and GitHub Alerts](references/antigravity/kitchen-sink/01-frontmatter-headings-alerts.jpg)

- Leading Frontmatter renders as a clean borderless two-column key-value grid with no outer box or `METADATA` header.
- `H1`–`H6` have no automatic underlines; horizontal rules appear only at explicit `---` thematic breaks.
- All 5 GitHub Alerts render in Dark Mode without box borders or rectangular background tints—distinguished cleanly by a colored left bar and uppercase label.

### `REF-02` — GFM Tables · Task Lists & Nested Blockquotes · Code Blocks

![REF-02: GFM Tables, Task Lists, Nested Blockquotes, and Code Blocks](references/antigravity/kitchen-sink/02-tables-tasks-code.png)

- Tables include crisp inner vertical and horizontal dividers with uniform row backgrounds (no zebra striping).
- Completed checkboxes (`[x]`) dim the entire item text (`"rustc 1.98.1 도구체인 고정"`, `"워크스페이스 5-크레이트 경계 분리"`) and inline code pills into muted gray.
- Code block headers contain only the language label and right-aligned copy control with no horizontal separator rule above the code.

### `REF-03` — LaTeX Math · Currency Guards · Mermaid Diagrams

![REF-03: Inline and Display Math, Mermaid Flowchart and Sequence Diagram](references/antigravity/kitchen-sink/03-math-mermaid.png)

- Inline math (`$E = mc^2$`, `$a^2 + b^2 = c^2$`) renders naturally inline with italic variables and superscripts rather than monospace code pills.
- Display math (quadratic formula, Gaussian integral) sits centered on the canvas with no card frame or border.
- Mermaid diagram cards size tightly to each diagram's intrinsic dimensions (`flowchart`, `sequenceDiagram`, `stateDiagram`) instead of stretching to full `780px` width.

### `REF-04` — Mermaid Syntax Fallback · Antigravity Carousel · Footnotes

![REF-04: Mermaid Error Fallback, Antigravity Carousel, and Footnote Return](references/antigravity/kitchen-sink/04-mermaid-fallback-carousel-footnote.png)

- `flowchart INVALID_SYNTAX` degrades safely into a `⚠️ Failed to render Mermaid diagram: ...` banner above the original source code card.
- `7. Antigravity Carousel 블록` uses a borderless `[Previous]  ▬ • •  [Next]` navigation strip directly over the rendered slide body.
- Footnotes render as numbered items (`"1. 각주 테스트: pulldown-cmark 의 GFM Footnotes 확장으로 파싱됩니다. ↩"`) with a `↩` back-reference indicator.

---

## 3. Component Visual Analysis (12 Core Elements)

Key design rules distilled by comparing Antigravity (`REF-01`–`REF-04`) against Penna's baseline `ui-capture` output (`01`–`06`):

1. **Canvas & Surface Hierarchy (Borderless-First):** Antigravity uses a near-obsidian canvas (`#0A0B0E`–`#0D0F12`) and reserves `#14161A` surfaces + `#20242C` 1px borders strictly for elements requiring structural boundaries (tables, code cards, Mermaid cards, error banners)—leaving Frontmatter, display math, Carousels, and Dark Alerts borderless.
2. **YAML Frontmatter (`REF-01`):** Borderless muted monospace keys (`title`, `author`, `date`, `tags`) + bright values separated cleanly from body content by explicit `---`.
3. **Headings `H1`–`H6` & Rules (`REF-01`):** No auto-inserted underlines on `H1`/`H2`; draw `rule::horizontal(1)` solely on `BlockKind::ThematicBreak`. Inline footnote markers render as superscript digits (`1`) rather than `[1]`.
4. **Inline Typography — Code Pills & Math (`REF-01`, `REF-02`, `REF-03`):** Borderless dark blue-slate inline code pills (`#181C24` background, `#93B4E8` text) while preserving `$100` / `\$50` / `$ 200` currency false-positive guards.
5. **5 GitHub Alerts (`REF-01`):** In Dark Mode, drop outer card borders and background tints in favor of a crisp `3px` colored left bar and uppercase label.
6. **GFM Tables (`REF-02`):** `8px` rounded border, subtle header fill (`#14161B`), and both horizontal and vertical `1px` grid rules with uniform row shading.
7. **Task Lists & Nested Blockquotes (`REF-02`):** Circular `16px` checkboxes, full muted dimming (`#6B7280`) across completed item text and inline code, and slim `2px`–`3px` blockquote bars.
8. **Code Blocks (`REF-02`):** `#111318` dark card with language label + minimal copy control (no header divider rule) and high-contrast syntax colors.
9. **Display LaTeX Math (`REF-03`):** Centered directly on the canvas with vertical breathing room and no surrounding box border.
10. **Mermaid Diagrams & Fallback (`REF-03`, `REF-04`):**
    - Content-sized charcoal cards (`#1E2128` monochrome nodes, `#3A3F4B` borders), crisp single-line sequence labels (`"즉시 버퍼 반영 (< 16ms)"`), and strict header validation so malformed `flowchart INVALID_SYNTAX` diagrams trigger `CachedAsset::Fallback` rather than rendering leniently.
11. **Antigravity Carousel (`REF-04`):** Borderless `Previous` · `▬ • •` · `Next` bar over slide content (replacing boxed `CAROUSEL` headers).
12. **Footnotes (`REF-04`):** Numbered bottom list with `↩` return arrow alongside superscript inline citations.

---

## 4. Visual Gap Matrix & Backlog

| Priority | Target Area | Baseline Penna Behavior | Antigravity Target (`DESIGN-01`) | Target Crates |
| :--- | :--- | :--- | :--- | :--- |
| **P0** | Mermaid Error Fallback | `flowchart INVALID_SYNTAX` parsed leniently as `A -> ??? -> B` | Pre-validate diagram headers/syntax so invalid inputs emit `Fallback` + 2-tier warning banner & raw code card | `penna-render`, `penna-app` |
| **P0** | Dark Alerts, Frontmatter & Display Math | Boxed cards/borders applied across Alerts, Frontmatter, and display math | Tintless Dark Alerts (3px left bar only), borderless 2-col Frontmatter, frameless centered display math | `penna-app` |
| **P0** | Remove Auto `H1`/`H2` Underlines | `rule::horizontal(1)` inserted below every `H1`/`H2` | Render horizontal rules strictly for explicit `---` (`ThematicBreak`) | `penna-app` |
| **P1** | Task Completion Dimming & Checkboxes | Square checkboxes; completed text remained bright | Circular checkboxes + muted dimming across completed item text and inline code | `penna-app` |
| **P1** | Mermaid Sizing, Labels & Palette | Full-width card, blue node borders, wrapped sequence labels | Shrink-wrapped charcoal card, monochrome nodes/arrows, single-line sequence labels | `penna-render`, `penna-app` |
| **P1** | GFM Tables & Code Chrome | No vertical column lines; code header rule + outlined `[Copy]` | Inner vertical + horizontal grid (no striping); clean header + high-contrast palette | `penna-app`, `penna-render` |
| **P1** | Carousel & Footnote UX | Boxed `CAROUSEL` header + `< 1 / 3 >`; `[1]` footnotes | Borderless `Previous` · `▬ • •` · `Next` bar; superscript citations + `1. ... ↩` | `penna-app`, `penna-core` |
| **P2** | Inline Math & Code Pill Polish | `MathInline` monospace fallback; 1px border on code pills | Inline italic/rendered math; borderless `#181C24` / `#93B4E8` code pills | `penna-render`, `penna-app` |

> [!TIP]
> After implementing backlog changes, run both `.\scripts\cargo-msvc.cmd verify` and `.\scripts\cargo-msvc.cmd ui-capture` and compare `target\ui-captures\` outputs directly against `REF-01`–`REF-04`.

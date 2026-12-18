# UX & Design Specification

| Field | Value |
| :--- | :--- |
| **Document ID** | `PRD-03` |
| **Version** | `v1.1` |
| **Date** | `2026-12-17` (updated `2026-12-18`) |
| **Status** | `Ready for Kickoff` |

> [!NOTE]
> **Golden Visual Baseline:** Detailed Dark/Light palette tokens and component density are validated against real Google Antigravity viewer captures documented in [`DESIGN-01` (antigravity-visual-benchmark.md)](../design/antigravity-visual-benchmark.md) and archived under `docs/design/references/antigravity/kitchen-sink/`.

---

## 1. Design Principles

1. **Content First:** UI chrome (buttons, borders, icons) stays lightweight so document prose and diagrams occupy primary visual focus.
2. **Effortless Typography:** Generous line height (`1.7`), optimal line measure (`780px` default — ~65–80 Latin characters or ~38–48 Hangul syllables per line), and clear inter-paragraph rhythm reduce eye strain across long specs.
3. **Calm Chrome:** Avoid saturated UI clutter; pair neutral obsidian/slate surfaces with restrained semantic accents exclusively for Alerts, links, and active indicators.
4. **Instant Feedback:** Hover states, code copy confirmation, checkbox toggles, carousel steps, and save indicators respond within `< 100 ms`.

---

## 2. Application Layout & Mode Transitions

### 2.1 Primary Layout (Split Mode Reference)

```text
+----------------------------------------------------------------------------------+
| Penna | README.md x | 01-arch.md* x | ... [+]                       ─  □  ×      | <- Compact Tab/Titlebar
| [Files] 01-arch.md                        [Reader | Split | Live] [TOC] [Settings]| <- Top Toolbar
+---------------+-----------------------------------+------------------------------+
|  WORKSPACE    |   H2  Todo  Alert  Code  Table    |  DOCUMENT PREVIEW            | <- Snippet Bar (Split)
|  v docs/      |-----------------------------------+------------------------------+
|    > prd/     |   1 | # Penna Architecture        |                              |
|    v tech/    |   2 |                             |   Penna Architecture         |
|      01-..md  |   3 | > [!NOTE]                   |   +----------------------+   |
|      02-..md  |   4 | > Pure Rust Pipeline        |   | NOTE                 |   |
|               |   5 |                             |   | Pure Rust Pipeline   |   |
|  OUTLINE      |   6 | ```mermaid                  |   +----------------------+   |
|  - Overview   |   7 | flowchart LR                |                              |
|  - Crates     |   8 |   A --> B                   |   [ A ] ---> [ B ]           |
|    - Core     |   9 | ```                         |                              |
|    - Render   |  10 |                             |                              |
+---------------+-----------------------------------+------------------------------+
|  [=]  Ln 7, Col 15 | UTF-8 | 1,420 words | Clean        Width: Full | Dark | v1.0 | <- Status Bar
+----------------------------------------------------------------------------------+
```

- **Reader Mode:** Editor pane and snippet bar collapse so the rendered document centers cleanly (`max-width: 780px` default); Workspace sidebar and Outline TOC remain independently toggleable.
- **Minimum Window Size:** `800 x 520 px` (`1280 x 820 px` default).

### 2.2 Reading & Editing State Machine

```mermaid
stateDiagram-v2
    [*] --> ReaderMode : "Open file (default)"
    ReaderMode --> SplitMode : "Ctrl+E or click Split"
    SplitMode --> ReaderMode : "Ctrl+E or click Reader"
    SplitMode --> LiveHybridMode : "Select Live mode (v1.0)"
    LiveHybridMode --> ReaderMode : "Switch to Reader (Ctrl+E)"
    LiveHybridMode --> SplitMode : "Edit raw source side-by-side"

    state ReaderMode {
        [*] --> CleanReading
        CleanReading --> SurgicalCheckboxToggle : "Click task checkbox"
        SurgicalCheckboxToggle --> CleanReading : "3-byte replace & atomic save"
    }
```

---

## 3. Core User Journey Flow

```mermaid
flowchart LR
    Open["Open File (CLI / Explorer / Drop)"] --> Watch["Watch File & Parse (< 80ms)"]
    Watch --> Read["Read in Reader Mode & Navigate TOC"]
    Read -->|"External edit (AI/Git)"| CheckDirty{"Unsaved local edits?"}
    CheckDirty -->|"No (Clean)"| AutoReload["Auto-reload & preserve scroll"]
    CheckDirty -->|"Yes (Dirty)"| ConflictBanner["Show conflict resolution banner"]
    Read -->|"Ctrl+E / Edit needed"| Edit["Enter Split Mode"]
    Edit --> Assist["Slash (/) snippets, toolbar & image drop"]
    Assist --> Sync["Bidirectional sync + async Mermaid/LaTeX render"]
    Sync --> Save["Ctrl+S atomic write"]
```

---

## 4. Design Tokens

Light and Dark theme palettes calibrated to Antigravity's neutral readability:

### 4.1 Core Color Palette

| Token | Role | Light Mode | Dark Mode |
| :--- | :--- | :--- | :--- |
| `bg.canvas` | Main document / preview canvas | `#FFFFFF` | `#0B0D10` |
| `bg.surface` | Sidebar, tab strip, toolbar, cards | `#F6F8FA` | `#14161A` |
| `bg.elevated` | Popovers, menus, modals | `#FFFFFF` | `#1C2026` |
| `bg.code` | Code block card background | `#F3F5F8` | `#111318` |
| `bg.code_pill` | Inline code pill background (`DESIGN-01`) | `#EEF1F5` | `#181C24` |
| `fg.code_pill` | Inline code pill text (`DESIGN-01`) | `#24292F` | `#93B4E8` |
| `border.subtle` | Rules, table grids, card borders | `#E5E7EB` | `#20242C` |
| `border.focus` | Focused inputs & rings | `#2563EB` | `#3B82F6` |
| `text.primary` | Headings & body prose | `#1F2328` | `#E6EDF3` |
| `text.emphasis` | CJK emphasis/italic secondary tone (`DESIGN-01`) | `#4B5563` | `#B8C7DF` |
| `text.secondary` | Blockquotes, captions, metadata | `#57606A` | `#9CA3AF` |
| `text.muted` | Line numbers, inactive labels, completed items | `#8B949E` | `#6B7280` |
| `accent.primary` | Links, active mode/TOC indicators | `#2563EB` | `#60A5FA` |
| `selection.bg` | Text selection highlight | `rgba(37,99,235,0.16)` | `rgba(96,165,250,0.24)` |

### 4.2 GitHub Alerts (5 Variants)

| Alert Kind | Left Bar (`3px`–`4px`) | Title Color | Background Tint (Light) | Background Tint (Dark, `DESIGN-01`) | Meaning |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `NOTE` | `#0969DA` | `#0969DA` / `#58A6FF` | `#F0F6FF` | `transparent` (borderless, left bar only) | Informational note |
| `TIP` | `#1A7F37` | `#1A7F37` / `#3FB950` | `#F0FDF4` | `transparent` (borderless, left bar only) | Helpful tip |
| `IMPORTANT` | `#8250DF` | `#8250DF` / `#A371F7` | `#FAF5FF` | `transparent` (borderless, left bar only) | Key requirement |
| `WARNING` | `#9A6700` | `#9A6700` / `#D29922` | `#FFFBEB` | `transparent` (borderless, left bar only) | Caution / warning |
| `CAUTION` | `#CF222E` | `#CF222E` / `#F85149` | `#FEF2F2` | `transparent` (borderless, left bar only) | Critical danger |

### 4.3 Typography & Spacing Scale

- **Spacing Grid:** `4px` base (`4, 8, 12, 16, 24, 32, 48px`)
- **Readable Width:** `780px` default (`Medium`), configurable (`Narrow 640px`, `Wide 960px`, `Full`)
- **Bundled Fonts (`SIL OFL 1.1`) & Custom Fonts (`assets/fonts/`):**
  - **Prose (`prose_font`):** `Pretendard` *(default)* · `Wanted Sans` · `SUIT` · `Gowun Batang` · `System` (`Malgun Gothic` -> `Segoe UI`)
  - **Monospace (`mono_font`):** `JetBrains Mono` *(default)* · `D2Coding` · `System` (`Cascadia Mono` -> `Consolas`)
  - **Custom Fonts:** Drop `.ttf`/`.otf` files in `%APPDATA%\Penna\fonts\` (Installed) or `<exe_dir>\fonts\` (Portable) and select the family name under `Settings -> Typography`.

| Element | Size | Weight | Line Height | Vertical Spacing | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `H1` | `28px`–`30px` | `700` | `1.3` | `4 / 20px` | No automatic underline (`---` only on explicit thematic breaks) |
| `H2` | `22px`–`23px` | `650` | `1.35` | `18–32 / 14px` | No automatic underline |
| `H3` | `18.5px`–`19px` | `600` | `1.4` | `10–24 / 10px` | |
| `H4`–`H6` | `16px` / `15px` / `14px` | `600` | `1.45` | `6–16 / 8px` | `H6` uses `text.secondary` |
| **Body** | `16px` (`1rem`) | `400` | `1.7` | `14px` block gap | Adjustable `14–22px` |
| **Frontmatter** | `13.5px` | `400` | `1.5` | `8px` bottom | Borderless 2-column key-value list (no `METADATA` box) |
| **Inline Code** | `13.5px` | `500` | inherit | `1ch` padding, `4px` radius | `bg.code_pill` + `fg.code_pill`, borderless |
| **Code Block** | `13.5px` | `400` | `1.55` | `14–16px` padding | `8px` radius, `bg.code` surface, horizontal scroll |
| **Display Math** | `16pt` | - | - | `10–16px` padding | Centered directly on canvas without card border |
| **Inline Math** | Proportional | - | inherit | Transparent | Rendered inline (`$...$` / `\(...\)`) |
| **Blockquote** | `15.5px` | `400` | `1.65` | `4–16px` vertical | `2px`–`3px` left bar + `text.secondary` |
| **Table** | `14px`–`14.5px` | Header `600` / Body `400` | `1.5` | `8px 12px` cell padding | `8px` rounded border + inner `1px` vertical & horizontal grid lines |

---

## 5. Component Interaction Specifications

1. **Code Blocks:** Top-right header displays language tag + copy button (`Copied` feedback on click), without heavy divider rules between header and code.
2. **Carousel Blocks:** Borderless top bar with `Previous` pill · centered dot indicators (`▬ • •`) · `Next` pill, followed by borderless slide content.
3. **Image Lightbox:** Clicking any body image opens a dark translucent modal (`rgba(0,0,0,0.75)`) displaying the image caption, pixel dimensions (`width x height`), and `Close (Esc)`.
4. **Checkbox Toggle:** Task checkboxes (`16px`) perform surgical 3-byte replacement immediately on click in Reader Mode; completed (`[x]`) items dim both prose and inline code to `text.muted`.
5. **Mermaid Diagrams & Fallback:** Rendered inside compact content-sized charcoal cards (`bg.surface`). Syntax errors degrade cleanly into a two-card warning banner + original source block with zero panics.
6. **Footnotes:** Inline markers render as superscript digits (`¹`), paired with numbered bottom definitions and a `↩` return indicator.
7. **Slash Snippets & Quick Open:** Popovers dismiss cleanly on `Esc` or outside backdrop clicks.
8. **External Change Conflict Banner:** Sticky `WARNING`-tinted bar directly under the top toolbar until the user chooses `Reload from Disk` or `Keep My Edits`.

---

## 6. Accessibility & CJK / Korean IME UX

- **Keyboard-First Navigation:** Switch tabs, open Quick Open (`Ctrl+P`), toggle sidebars (`Ctrl+B` / `Ctrl+Shift+L`), toggle modes (`Ctrl+E`), open Settings (`Ctrl+,`), and dismiss overlays (`Esc`) without needing a mouse.
- **Korean 2-Beolsik IME Stability:**
  - Preedit underlines and caret offsets track exact glyph advance during Hangul composition (`ㄱ -> 가 -> 각`).
  - Slash-command (`/` ) popovers stay suppressed while `is_composing` is true.
  - Preview reparses wait for composition commit or `50–80 ms` debounce to eliminate flickering on intermediate jamo.
- **Mixed Line Wrapping:** Natural word wrapping for Latin prose combined with syllable-boundary CJK wrapping and clean spacing around inline code pills.

# Penna Golden Test Fixtures

This directory contains canonical Markdown fixtures used to verify `penna-core` parsing,
`penna-render` output, and `penna-app` layout across all releases.

## Primary Living Fixtures (Repository Docs)

Per `docs/tech/03-implementation-roadmap.md`, the 7 project specification documents serve as
the first real-world golden fixtures:

1. `README.md` — Project overview, GitHub Alerts, Markdown tables, internal relative links.
2. `docs/prd/01-product-overview.md` — Product overview, KPI tables, GitHub Alerts, competitive matrix.
3. `docs/prd/02-functional-spec.md` — Multi-backtick carousel snippet, inline code, tables, alerts.
4. `docs/prd/03-ux-and-design-spec.md` — ASCII wireframes, Mermaid `stateDiagram-v2` and `flowchart LR`, design tokens.
5. `docs/tech/01-tech-stack-evaluation.md` — ADR tables, inline math/code, alerts.
6. `docs/tech/02-system-architecture.md` — Mermaid `flowchart TD` and `sequenceDiagram`, Rust code blocks.
7. `docs/tech/03-implementation-roadmap.md` — Mermaid `flowchart LR`, task lists (`- [ ]`), TOML blocks, alerts.

## Synthetic Edge-Case Fixtures

- [`kitchen-sink.md`](kitchen-sink.md) — Single document exercising YAML Frontmatter, H1–H6,
  all 5 GitHub Alerts + lowercase/nested variants, aligned GFM tables, nested task lists,
  code blocks, LaTeX math + currency false-positive guards, Mermaid valid/invalid fallback blocks,
  4-backtick Carousel slides, footnotes, and Korean/English CJK wrapping.

## Golden Visual Reference (Antigravity Baseline)

The canonical Antigravity rendering of [`kitchen-sink.md`](kitchen-sink.md) is archived and analyzed in
[`docs/design/antigravity-visual-benchmark.md`](../../docs/design/antigravity-visual-benchmark.md) (`DESIGN-01`):

1. [`01-frontmatter-headings-alerts.jpg`](../../docs/design/references/antigravity/kitchen-sink/01-frontmatter-headings-alerts.jpg) — Frontmatter, H1–H6, GitHub Alerts
2. [`02-tables-tasks-code.png`](../../docs/design/references/antigravity/kitchen-sink/02-tables-tasks-code.png) — GFM Table grid, Circular task lists, Code blocks
3. [`03-math-mermaid.png`](../../docs/design/references/antigravity/kitchen-sink/03-math-mermaid.png) — Inline/display LaTeX math, Mermaid flowchart & sequence diagrams
4. [`04-mermaid-fallback-carousel-footnote.png`](../../docs/design/references/antigravity/kitchen-sink/04-mermaid-fallback-carousel-footnote.png) — Mermaid error fallback, Antigravity Carousel, Footnotes

Run `.\scripts\cargo-msvc.cmd ui-capture` to capture Penna's live rendering under `target\ui-captures\` and compare side by side against these references.

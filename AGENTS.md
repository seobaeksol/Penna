---
description: Workspace engineering rules, architecture invariants, performance budgets, and verification gates for Penna.
---

# Penna Workspace Rules (`AGENTS.md`)

**Penna** is a 100% pure-Rust native Markdown viewer and editor (zero Electron, zero WebView, zero Node.js) targeting Windows 11 first (`x86_64-pc-windows-msvc`) while keeping the domain core portable to macOS and Linux.

## 1. Source of Truth (Specification Index)

Before implementing or modifying behavior, treat these documents as the authoritative specification:
- Overview: [README.md](README.md)
- Product & Vision (`PRD-01`): [docs/prd/01-product-overview.md](docs/prd/01-product-overview.md)
- Functional Spec (`PRD-02`): [docs/prd/02-functional-spec.md](docs/prd/02-functional-spec.md)
- UX & Design Tokens (`PRD-03`): [docs/prd/03-ux-and-design-spec.md](docs/prd/03-ux-and-design-spec.md)
- Visual Benchmark (`DESIGN-01`): [docs/design/antigravity-visual-benchmark.md](docs/design/antigravity-visual-benchmark.md)
- Tech Stack & ADRs (`TECH-01`): [docs/tech/01-tech-stack-evaluation.md](docs/tech/01-tech-stack-evaluation.md)
- System Architecture (`TECH-02`): [docs/tech/02-system-architecture.md](docs/tech/02-system-architecture.md)
- Implementation Roadmap (`TECH-03`): [docs/tech/03-implementation-roadmap.md](docs/tech/03-implementation-roadmap.md)

## 2. Non-Negotiable Engineering Rules

1. **100% Pure Rust & Zero WebView:** Never introduce Electron, Tauri/OS WebView, Chromium, Node.js, or external CLI runtime dependencies (such as `mermaid-cli`). Keep C/C++ build dependencies out of the default build.
2. **Strict 5-Crate Architecture Boundaries (`TECH-02`):**
   - `crates/penna-core`: `DocumentIr`, `pulldown-cmark`, Alerts/Carousel/Frontmatter/TOC, byte-span surgical edits. **Forbids** file I/O (`std::fs`, `notify`, `tempfile`), OS dialogs (`rfd`), sibling crates, and any GUI crate.
   - `crates/penna-editor`: `ropey` buffer, selections, Undo/Redo transactions, smart continuation, slash-command text insertion, line/offset mapping. **Forbids** GUI event loops/frameworks, `penna-render`, `penna-fs`, `penna-app`.
   - `crates/penna-render`: `syntect`, Mermaid/LaTeX-to-SVG-to-`tiny-skia` rasterization, image decoding, worker pool, `128MB` LRU cache. **Forbids** GUI frameworks and returning UI widget types (return pure RGBA buffers or style spans only).
   - `crates/penna-fs`: atomic writes (`tempfile`), `notify` external-change watcher + `last_self_write_hash` filter, `./assets/` media storage, `config.toml`. **Forbids** Markdown parsing (`pulldown-cmark`, `comrak`), sibling crates, and GUI frameworks.
   - `crates/penna-app`: GUI shell (`GPUI` primary per `ADR-01`, `Iced` fallback if Windows Korean IME spike blocks). No parsing or editing business logic directly in the UI shell.
   - All 4 domain crates must keep `#![forbid(unsafe_code)]`.
3. **Zero Panics in Production Code:** `unwrap_used`, `expect_used`, `panic`, `dbg_macro`, and `unimplemented` are denied by `[workspace.lints.clippy]`. Invalid Markdown, malformed LaTeX, or unsupported Mermaid diagrams must **never** crash the app—degrade gracefully to the original source block with an error/warning badge.
4. **Surgical Byte-Span Edits (`source_span: Range<usize>`):** Every IR node preserves its exact UTF-8 byte span. Reader Mode checkbox toggles must replace only the 3-byte `[ ]` / `[x]` slice without re-serializing whitespace, indentation, or `CRLF`/`LF` line endings.
5. **Never Block the UI Thread:**
   - Pass `ropey::Rope` snapshots (`O(1)` clone) to background parsing after a `50-80ms` debounce.
   - Dispatch Mermaid layout, LaTeX typesetting, and large image decoding to the `penna-render` worker pool; render placeholders until `AssetReady` arrives.
   - Virtualize document block rendering (viewport `+/-800px`) for 10,000+ line documents.

## 3. Performance Budgets (`PRD-01`)

All architectural and dependency choices must respect these Release-build targets on Windows 11 (`x86_64`):
- Cold start (50KB `.md` via CLI to first frame): `< 150 ms`
- Idle memory (1,000-line doc + 3 images): `< 50 MB` Working Set
- Release binary size (`penna.exe` with bundled fonts/syntaxes): `< 25 MB`
- Scroll performance (10,000 lines, 30 code blocks, 10 tables): `>= 60 FPS` (target `120 FPS`, `< 1%` frame drop)
- Split Mode keystroke-to-paint latency: `< 16 ms`
- Preview update debounce: `<= 80 ms`
- Mermaid / LaTeX LRU cache hit: `< 2 ms`

## 4. Windows, Korean (CJK) IME, and Shell Rules (`PRD-03`)

- **DirectWrite Font Fallbacks:** Sans: `Inter` -> `Pretendard` -> `Malgun Gothic` -> `Segoe UI`; Mono: `JetBrains Mono` -> `D2Coding` -> `Cascadia Mono` -> `Consolas`.
- **Korean IME Preedit Guard:** Track `is_composing` during Hangul 2-beolsik composition (`ㄱ -> 가 -> 각`). Draw preedit underline and caret at exact glyph width, suppress slash-command (`/`) popovers while composing, and avoid flickering previews on intermediate jamo.
- **Windows PowerShell 5.1 Hygiene:** Commands run in Windows PowerShell 5.1 (never use `&&` or `||`; use `;` and check `$LASTEXITCODE`).

## 5. Mandatory Definition of Done

After any Rust, config, or fixture change, run the full workspace verification gate and confirm exit code `0`:
```powershell
cargo verify
```
Use `cargo check-env` to diagnose Rust toolchain, Git, or Windows SDK issues. In Windows shells without MSVC `vcvars64` preloaded (such as non-Developer terminals), run `.\scripts\cargo-msvc.cmd verify` and `.\scripts\cargo-msvc.cmd check-env`. Do not commit changes (`git commit`) without explicit user request and configured git identity.

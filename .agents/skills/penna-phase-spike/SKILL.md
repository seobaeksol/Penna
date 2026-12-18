---
name: penna-phase-spike
description: >-
  Execute and evaluate Penna's Phase 0 Go/No-Go technical spikes: Spike A (GPUI
  Windows DirectWrite and Korean 2-beolsik IME composition with Iced fallback
  criteria) and Spike B (pure-Rust Mermaid and LaTeX to SVG/tiny-skia rendering).
  Use when running Phase 0 validation or evaluating GUI/rendering backends.
---

# Penna Phase 0 Go/No-Go Spike Protocol

Follow `docs/tech/01-tech-stack-evaluation.md` (`ADR-01`, `ADR-05`) and `docs/tech/03-implementation-roadmap.md` (Phase 0). Keep spike code isolated from `penna-core`, `penna-editor`, `penna-render`, and `penna-fs` boundaries.

## Spike A: Windows GPUI DirectWrite & Korean IME (`ADR-01`)

### Verification Steps
1. Open a minimal Win32 window via GPUI inside `penna-app` (or an isolated spike example binary).
2. Render mixed text using the `PRD-03` font fallback chain:
   - Sans: `Inter` -> `Pretendard` -> `Malgun Gothic` -> `Segoe UI`
   - Mono: `JetBrains Mono` -> `D2Coding` -> `Cascadia Mono` -> `Consolas`
3. Test Korean 2-beolsik IME composition step-by-step:
   - Type `r` (`ㄱ`) -> `k` (`가`) -> `r` (`각`) -> `k` (`가가`).
   - Verify preedit underline renders cleanly, cursor/caret matches glyph width, and backspace during composition edits jamo rather than dropping the whole syllable unexpectedly.
   - Verify committed characters fire commit events cleanly without duplicating the final syllable or corrupting `is_composing`.
4. Measure cold-start time to first frame against the `< 150 ms` target.

### Go / No-Go Decision Gate
- **GO (Keep GPUI):** DirectWrite CJK+Mono rendering works cleanly, Korean IME composition/caret/backspace behaves reliably (or any minor issue is resolved within 3 days).
- **NO-GO (Switch `penna-app` to `Iced`):** If GPUI Windows IME composition exhibits unfixable dropped jamo, stuck preedit, or missing Win32 IME APIs within 3 days, switch **only** `penna-app` to `Iced` (`cosmic-text`) per `ADR-01`. Domain crates (`penna-core`, `penna-editor`, `penna-render`, `penna-fs`) require zero changes.

## Spike B: Pure-Rust Mermaid & LaTeX Pipeline (`ADR-05`)

### Verification Steps
1. Test `mermaid-rs-renderer` + `usvg`/`resvg` + `tiny-skia` on:
   - A sample `flowchart LR` and `sequenceDiagram` from `tests/fixtures/kitchen-sink.md`.
   - Light and Dark theme color injection.
   - Intentionally malformed Mermaid input (must return a structured error and never panic).
2. Test `latex-rust` (and compare `mitex` + Typst math subset if macro coverage gaps appear) on:
   - Inline `$E = mc^2$` and block quadratic formula `x = (-b +/- sqrt(b^2 - 4ac)) / (2a)`.
   - `align` / `cases` / matrix environments and `STIX Two Math` font availability.
   - Malformed LaTeX input (must return a structured error for fallback badge rendering).
3. Rasterize SVGs at `scale_factor` `1.0x`, `1.5x`, and `2.0x` via `resvg`/`tiny-skia` and verify crisp RGBA output.

## Exit Criteria
- Document spike results, measured cold start, and Go/No-Go decision before beginning Phase 1 implementation.
- Run `cargo verify` after integrating or cleaning up spike targets.

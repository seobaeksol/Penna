---
name: penna-verify
description: >-
  Run Penna's workspace verification gates, environment diagnostics, architecture
  boundary checks, and KPI budget measurements. Use after editing Rust crates,
  fixtures, or build configuration, or when diagnosing Windows toolchain or
  dependency-boundary failures.
---

# Penna Verification & KPI Check

Use this runbook to verify code quality, `TECH-02` crate boundaries, and `PRD-01` performance targets on Windows.

## 1. Environment Check

Run the diagnostic runner whenever toolchain, linker, or Windows SDK issues are suspected:

```powershell
cargo check-env
```

In non-Developer Windows shells without MSVC `vcvars64` preloaded, use the wrapper:

```powershell
.\scripts\cargo-msvc.cmd check-env
```

Confirm `rustc` (`1.98.1`), `cargo`, `rustfmt`, `clippy-driver`, `git`, Visual Studio 2022, and Windows 10/11 SDK libs are all `[OK]`.

## 2. Full Workspace Verification Gate

Run the standard gate after every code or configuration change:

```powershell
cargo verify
# Or in a plain Windows shell without vcvars64:
.\scripts\cargo-msvc.cmd verify
```

Flags:
- `cargo xtask verify --quick`: Skips `cargo doc --workspace --no-deps` for fast local iteration.
- `cargo xtask verify --fix`: Runs `cargo fmt --all` before Clippy, tests, docs, and boundary checks.

What `cargo verify` (`xtask/src/main.rs`) enforces:
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings` (with `unwrap_used`, `expect_used`, `panic`, `dbg_macro`, `unimplemented` denied)
3. `cargo test --workspace` (including `crates/penna-core/tests/golden_fixtures.rs`)
4. `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`
5. `TECH-02` architecture dependency boundary guard via `cargo tree` (direct and transitive) and `#![forbid(unsafe_code)]` on all 4 domain crates (`penna-core`, `penna-editor`, `penna-render`, `penna-fs`).

## 3. Troubleshooting Boundary Violations

If the architecture boundary guard reports a violation:
- `penna-core` must never depend on `std::fs` wrappers (`notify`, `tempfile`, `rfd`), GUI crates, or sibling crates. Move I/O to `penna-fs` and pass `&str`/`&[u8]` or `Range<usize>` into `penna-core`.
- `penna-editor` must never depend on GUI event loops, `penna-render`, or `penna-fs`.
- `penna-render` must never depend on GUI crates or return UI widget types; return RGBA pixel buffers (`Vec<u8>`, width, height) or style spans.
- `penna-fs` must never parse Markdown (`pulldown-cmark`, `comrak`) or depend on sibling crates.

## 4. Release KPI Checks (When Benchmarking `penna-app`)

When measuring `PRD-01` targets on a release build:
1. Build release binary: `cargo build --release -p penna-app`
2. Check binary size (`< 25 MB` budget):
   `Get-Item target\release\penna.exe | Select-Object Name, Length`
3. Measure CLI cold start (`< 150 ms` budget) with `Measure-Command { .\target\release\penna.exe tests\fixtures\kitchen-sink.md }`.

## 5. Headless UI Visual Verification (`cargo ui-capture`)

After visual or layout changes in `penna-app` or `penna-render`, render canonical viewports without opening a desktop window and inspect the output PNGs with `read_file`:
```powershell
.\scripts\cargo-msvc.cmd ui-capture
```
Captured PNG screenshots are written under `target\ui-captures\` (`01-reader-dark-top-*.png` through `06-split-dark-*.png`). You can override the output directory or fixture path:
```powershell
.\scripts\cargo-msvc.cmd ui-capture --out target\ui-captures tests\fixtures\kitchen-sink.md
```
If the headless `wgpu` backend fails in an environment without GPU adapter access, run with `$env:ICED_TEST_BACKEND = "tiny-skia"`.

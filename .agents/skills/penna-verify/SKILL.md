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

Confirm `rustc` (`MSRV 1.98.1+`; sync local `stable` with CI via `rustup update stable`, e.g., `1.100.1+`), `cargo`, `rustfmt`, `clippy-driver`, `git`, Visual Studio 2022, and Windows 10/11 SDK libs are all `[OK]`.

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
3. `cargo test --workspace` (including `crates/penna-core/tests/golden_fixtures.rs` and `xtask` unit tests)
4. `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`
5. `TECH-02` architecture dependency boundary guard via `cargo tree` (direct and transitive, including forbidding `rfd` and `sys-locale` in all 4 domain crates) and `#![forbid(unsafe_code)]` on all 4 domain crates (`penna-core`, `penna-editor`, `penna-render`, `penna-fs`).

For release metadata & packaging hygiene checks (UTF-8 BOM on `packaging/windows/penna.iss`, version sync across `CHANGELOG.md` and localized `README` files), run:

```powershell
.\scripts\cargo-msvc.cmd release-check
```

## 3. Troubleshooting Boundary Violations

If the architecture boundary guard reports a violation:
- `penna-core` must never depend on `std::fs` wrappers (`notify`, `tempfile`, `rfd`), `sys-locale`, GUI crates, or sibling crates. Move I/O to `penna-fs` and pass `&str`/`&[u8]` or `Range<usize>` into `penna-core`.
- `penna-editor` must never depend on GUI event loops, `rfd`, `sys-locale`, `penna-render`, or `penna-fs`.
- `penna-render` must never depend on GUI crates, `rfd`, `sys-locale`, or return UI widget types; return RGBA pixel buffers (`Vec<u8>`, width, height) or style spans.
- `penna-fs` must never parse Markdown (`pulldown-cmark`, `comrak`), depend on `rfd` / `sys-locale`, or depend on sibling crates.

## 4. Release Packaging & KPI Checks (`cargo dist`)

When verifying release artifacts and `PRD-01` budgets:
1. Run `.\scripts\cargo-msvc.cmd release-check` to confirm `penna.iss` UTF-8 BOM (`EF BB BF`) and `Cargo.toml` version parity.
2. Run `.\scripts\cargo-msvc.cmd dist` to:
   - Run `release-check` automatically before packaging.
   - Build `target\release\penna.exe` and enforce the `< 25 MiB` budget.
   - Measure CLI `--smoke` startup time.
   - Build the Inno Setup 7.1+ installer (`Penna-<ver>-Setup-x64.exe`), Portable ZIP (`Penna-<ver>-Portable-x64.zip` with `penna.portable`), and `SHA256SUMS.txt` under `target\dist\`.
3. Optional standalone cold-start check (`< 150 ms` budget): `Measure-Command { .\target\release\penna.exe tests\fixtures\kitchen-sink.md }`.

## 5. Headless UI Visual Verification (`cargo ui-capture`)

After visual, layout, or i18n changes in `penna-app` or `penna-render`, render canonical viewports without opening a desktop window and inspect the output PNGs with `read_file`:
```powershell
.\scripts\cargo-msvc.cmd ui-capture
```
Captured PNG screenshots (19 files) are written under `target\ui-captures\`:
- `01-reader-dark-top-*.png` through `16-v1-width-popover-dark-*.png`: pinned to English so widget click checks (such as clicking `"Split"`) are OS-locale-independent.
- `17-i18n-ko-settings-*.png`, `18-i18n-ja-settings-*.png`, `19-i18n-zh-cn-settings-*.png`: verify Korean, Japanese, and Simplified Chinese UI rendering.

You can override the output directory or fixture path:
```powershell
.\scripts\cargo-msvc.cmd ui-capture --out target\ui-captures tests\fixtures\kitchen-sink.md
```
In CI or environments without GPU adapter access, run with software rendering:
```powershell
$env:ICED_TEST_BACKEND = "tiny-skia"; .\scripts\cargo-msvc.cmd ui-capture
```

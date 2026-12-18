# Contributing to Penna

Thank you for contributing to Penna! Before opening a pull request, please review the workspace invariants and verification gates below.

## 1. Non-Negotiable Architecture Rules (`TECH-02` / `AGENTS.md`)

1. **100% Pure Rust & Zero WebView**: Do not introduce Electron, OS WebView, Chromium, Node.js, or external CLI runtime dependencies.
2. **Strict 5-Crate Boundaries**:
   - `crates/penna-core`: Forbids file I/O (`std::fs`, `notify`, `tempfile`), OS dialogs (`rfd`), sibling crates, and GUI frameworks.
   - `crates/penna-editor`: Forbids GUI frameworks, `penna-render`, `penna-fs`, and `penna-app`.
   - `crates/penna-render`: Forbids GUI frameworks and returning UI widget types (return pure RGBA buffers or style spans only).
   - `crates/penna-fs`: Forbids Markdown parsers (`pulldown-cmark`, `comrak`), sibling crates, and GUI frameworks.
   - `crates/penna-app`: GUI shell only (never duplicate parsing or editing business logic directly inside UI code).
   - All 4 domain crates must preserve `#![forbid(unsafe_code)]`.
3. **Zero Panics in Production Code**: `unwrap()`, `expect()`, `panic!()`, `dbg!()`, and `unimplemented!()` are denied by `[workspace.lints.clippy]`.

## 2. Development & Verification Commands (Windows)

```powershell
# Check toolchain and Windows SDK environment
.\scripts\cargo-msvc.cmd check-env

# Format workspace code
.\scripts\cargo-msvc.cmd fmt --all

# Run full verification gate (fmt, Clippy -D warnings, tests, cargo doc, crate boundaries)
.\scripts\cargo-msvc.cmd verify

# Capture headless UI snapshots (target/ui-captures) for visual UI changes
.\scripts\cargo-msvc.cmd ui-capture
```

## 3. Commits, Documentation & Changelog

- **Conventional Commits** are recommended (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`, `test:`).
- Keep code, comments, internal specifications (`docs/prd/`, `docs/tech/`, `docs/design/`), and community files in **English**; only user-facing entry points (`README`, `docs/i18n/`, `penna.iss`) and app `i18n` tables are localized (`en`, `ko`, `ja`, `zh-CN`).
- For user-visible features, bug fixes, or performance changes, add a summary line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
- Ensure `.\scripts\cargo-msvc.cmd verify` passes with exit code `0` before submitting a PR.

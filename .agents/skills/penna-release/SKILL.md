---
name: penna-release
description: >-
  Standard release runbook for Penna: toolchain sync, semantic version bumping,
  4-language README & CHANGELOG synchronization, Inno Setup 7 UTF-8 BOM checks,
  local dist verification, tag publishing, and GitHub Actions release validation.
  Use when preparing or publishing a new Penna release.
---

# Penna Release Runbook (`vX.Y.Z`)

Follow this checklist whenever cutting a Penna release so local builds, GitHub Actions CI, and GitHub Releases (`Setup-x64.exe`, `Portable-x64.zip`, `SHA256SUMS.txt`) succeed cleanly on the first attempt.

## 1. Pre-Flight Toolchain & Workspace Hygiene

1. Sync local `stable` toolchain with GitHub Actions (`dtolnay/rust-toolchain@stable`) to avoid Clippy lint drift:
   ```powershell
   rustup update stable
   ```
2. Ensure a clean working tree (`git status --short`) and verify environment tools (`.\scripts\cargo-msvc.cmd check-env`).

## 2. Version & Metadata Synchronization

Update `X.Y.Z` consistently across all release-tracked files:
1. **`Cargo.toml`**: Update `[workspace.package].version = "X.Y.Z"`. (`xtask` and `penna-app` derive `env!("CARGO_PKG_VERSION")` from this automatically.)
2. **`CHANGELOG.md`**: Add `## [X.Y.Z] - YYYY-MM-DD` above the previous release using [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) formatting.
   - `.github/workflows/release.yml` extracts release notes by matching the exact `^## \[X\.Y\.Z\]` heading regex.
3. **`packaging/windows/penna.iss`**:
   - Update `#define MyAppVersion "X.Y.Z"`.
   - **CRITICAL:** Keep the file's **UTF-8 BOM (`EF BB BF`)** intact so Inno Setup 7 decodes Korean, Japanese, and Simplified Chinese `[CustomMessages]` cleanly.
4. **User Entry Points (4 Languages):** Update artifact version references (`Penna-X.Y.Z-Setup-x64.exe`, `Penna-X.Y.Z-Portable-x64.zip`) in:
   - `README.md` (English primary)
   - `docs/i18n/README.ko.md`
   - `docs/i18n/README.ja.md`
   - `docs/i18n/README.zh-CN.md`

## 3. Local Verification & Packaging Gates

Run all four gates locally (in Windows PowerShell 5.1, use `;` and inspect `$LASTEXITCODE`, never `&&` or `||`):

1. **Release metadata & BOM pre-flight:**
   ```powershell
   .\scripts\cargo-msvc.cmd release-check
   ```
2. **Full workspace verification gate (`fmt`, `clippy -D warnings`, `test`, `doc`, `TECH-02` boundaries):**
   ```powershell
   .\scripts\cargo-msvc.cmd verify
   ```
3. **Headless UI smoke & CJK visual inspection (19 PNGs):**
   ```powershell
   .\scripts\cargo-msvc.cmd ui-capture
   ```
   Spot-check captures in `target\ui-captures\` (including `17-i18n-ko-settings-*.png`, `18-i18n-ja-settings-*.png`, `19-i18n-zh-cn-settings-*.png`).
4. **Local distribution bundle (`< 25 MiB` budget + `--smoke` + Inno Setup 7 + Portable ZIP):**
   ```powershell
   .\scripts\cargo-msvc.cmd dist
   ```
   Confirm `target\dist\` contains `Penna-X.Y.Z-Setup-x64.exe`, `Penna-X.Y.Z-Portable-x64.zip`, and `SHA256SUMS.txt`.

## 4. Tag & Publish (Only on Explicit User Request)

1. Commit release changes and push `main`.
2. Create an annotated tag and push it:
   ```powershell
   git tag -a vX.Y.Z -m "Penna vX.Y.Z"
   git push origin main; git push origin vX.Y.Z
   ```
3. Monitor GitHub Actions `CI` (`ci.yml`) and `Release` (`release.yml`):
   ```powershell
   gh run list --limit 5
   gh run watch <run-id>
   ```
4. Verify the published GitHub Release contains all 3 assets (`Penna-X.Y.Z-Setup-x64.exe`, `Penna-X.Y.Z-Portable-x64.zip`, `SHA256SUMS.txt`) and proper changelog body:
   ```powershell
   gh release view vX.Y.Z
   ```

## 5. Release Troubleshooting

- **Inno Setup 6 vs 7:** `penna.iss` uses `SetupArchitecture=x64` and `WizardStyle=modern dynamic windows11 hidebevels`, which require **Inno Setup 7.1+** (`JRSoftware.InnoSetup.7`). When installed per-user via `winget`, `ISCC.exe` lives under `%LOCALAPPDATA%\Programs\Inno Setup 7\ISCC.exe` rather than `Program Files`.
- **Mojibake in Installer CJK UI:** Almost always caused by saving `packaging/windows/penna.iss` without UTF-8 BOM (`EF BB BF`). `cargo release-check` detects this immediately.
- **CI vs Local Clippy Drift:** Usually caused by an outdated local `stable` toolchain; run `rustup update stable` and re-run `.\scripts\cargo-msvc.cmd verify`.

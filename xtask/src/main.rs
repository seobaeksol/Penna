#![forbid(unsafe_code)]
//! Workspace task runner (`cargo verify`, `cargo check-env`, `cargo release-check`, `cargo dist`) for Penna.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy)]
struct ToolSpec {
    name: &'static str,
    version_arg: &'static str,
    required: bool,
}

#[derive(Debug, Clone, Copy)]
struct BoundaryRule {
    crate_name: &'static str,
    lib_rel_path: &'static str,
    forbidden_deps: &'static [&'static str],
}

const DOMAIN_BOUNDARIES: &[BoundaryRule] = &[
    BoundaryRule {
        crate_name: "penna-core",
        lib_rel_path: "crates/penna-core/src/lib.rs",
        forbidden_deps: &[
            "gpui",
            "iced",
            "eframe",
            "egui",
            "slint",
            "winit",
            "penna-editor",
            "penna-render",
            "penna-fs",
            "penna-app",
            "notify",
            "tempfile",
            "rfd",
            "sys-locale",
        ],
    },
    BoundaryRule {
        crate_name: "penna-editor",
        lib_rel_path: "crates/penna-editor/src/lib.rs",
        forbidden_deps: &[
            "gpui",
            "iced",
            "eframe",
            "egui",
            "slint",
            "winit",
            "penna-render",
            "penna-fs",
            "penna-app",
            "rfd",
            "sys-locale",
        ],
    },
    BoundaryRule {
        crate_name: "penna-render",
        lib_rel_path: "crates/penna-render/src/lib.rs",
        forbidden_deps: &[
            "gpui",
            "iced",
            "eframe",
            "egui",
            "slint",
            "winit",
            "penna-editor",
            "penna-app",
            "rfd",
            "sys-locale",
        ],
    },
    BoundaryRule {
        crate_name: "penna-fs",
        lib_rel_path: "crates/penna-fs/src/lib.rs",
        forbidden_deps: &[
            "gpui",
            "iced",
            "eframe",
            "egui",
            "slint",
            "winit",
            "penna-core",
            "penna-editor",
            "penna-render",
            "penna-app",
            "pulldown-cmark",
            "comrak",
            "rfd",
            "sys-locale",
        ],
    },
];

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Err("missing subcommand".to_string());
    };

    let root = repo_root()?;
    let cargo = cargo_bin();

    match cmd {
        "check-env" => run_check_env(),
        "verify" => {
            let mut quick = false;
            let mut fix = false;
            for flag in &args[1..] {
                match flag.as_str() {
                    "--quick" => quick = true,
                    "--fix" => fix = true,
                    other => return Err(format!("unknown verify flag: {other}")),
                }
            }
            run_verify(&root, &cargo, quick, fix)
        }
        "ui-capture" => run_ui_capture(&root, &cargo, &args[1..]),
        "dist" => run_dist(&root, &cargo),
        "release-check" => run_release_check(&root),
        "--help" | "-h" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("unknown subcommand: {other}"))
        }
    }
}

fn print_usage() {
    println!("Usage: cargo xtask <command>");
    println!("Commands:");
    println!("  check-env           Verify Rust toolchain, Git, and Windows build SDKs");
    println!(
        "  verify [--quick] [--fix]  Run fmt, clippy, tests, docs, and TECH-02 boundary guards"
    );
    println!(
        "  ui-capture [--out <dir>] [<fixture.md>]  Capture headless UI screenshots via iced_test"
    );
    println!(
        "  release-check       Verify Inno Setup BOM and v{PKG_VERSION} parity across CHANGELOG/READMEs"
    );
    println!(
        "  dist                Build release binary, verify KPIs, and stage v{PKG_VERSION} bundle"
    );
}

fn repo_root() -> Result<PathBuf, String> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir.parent().map(Path::to_path_buf).ok_or_else(|| {
        format!(
            "failed to resolve repo root from {}",
            manifest_dir.display()
        )
    })
}

fn cargo_bin() -> String {
    env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

fn run_check_env() -> Result<(), String> {
    println!("== Penna Environment Check ==");
    let tools = [
        ToolSpec {
            name: "rustc",
            version_arg: "--version",
            required: true,
        },
        ToolSpec {
            name: "cargo",
            version_arg: "--version",
            required: true,
        },
        ToolSpec {
            name: "rustfmt",
            version_arg: "--version",
            required: true,
        },
        ToolSpec {
            name: "clippy-driver",
            version_arg: "--version",
            required: true,
        },
        ToolSpec {
            name: "rust-analyzer",
            version_arg: "--version",
            required: false,
        },
        ToolSpec {
            name: "git",
            version_arg: "--version",
            required: true,
        },
    ];

    let mut missing: Vec<String> = Vec::new();
    for tool in tools {
        check_tool(tool, &mut missing);
    }

    check_windows_sdks(&mut missing);

    if missing.is_empty() {
        println!("Environment check passed.");
        Ok(())
    } else {
        Err(format!(
            "missing required tools/SDKs: {}",
            missing.join(", ")
        ))
    }
}

fn check_tool(tool: ToolSpec, missing: &mut Vec<String>) {
    let output = Command::new(tool.name).arg(tool.version_arg).output();
    match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let line = stdout.lines().next().unwrap_or("ok").trim();
            println!("  [OK]   {}: {line}", tool.name);
        }
        Ok(out) => {
            println!("  [WARN] {}: exited with {}", tool.name, out.status);
            if tool.required {
                missing.push(tool.name.to_string());
            }
        }
        Err(_) => {
            let status = if tool.required {
                "MISSING (REQUIRED)"
            } else {
                "MISSING (OPTIONAL)"
            };
            println!("  [FAIL] {}: {status}", tool.name);
            if tool.required {
                missing.push(tool.name.to_string());
            }
        }
    }
}

#[cfg(windows)]
fn check_windows_sdks(missing: &mut Vec<String>) {
    let vs_path = Path::new(r"C:\Program Files\Microsoft Visual Studio\2022");
    if vs_path.is_dir() {
        let editions = dir_child_names(vs_path);
        println!(
            "  [OK]   Visual Studio 2022: {} ({})",
            vs_path.display(),
            editions.join(", ")
        );
    } else {
        println!(
            "  [FAIL] Visual Studio 2022 not found at {}",
            vs_path.display()
        );
        missing.push("Visual Studio 2022".to_string());
    }

    let sdk_path = Path::new(r"C:\Program Files (x86)\Windows Kits\10\Lib");
    if sdk_path.is_dir() {
        let versions = dir_child_names(sdk_path);
        if versions.is_empty() {
            println!(
                "  [FAIL] Windows SDK Lib directory is empty at {}",
                sdk_path.display()
            );
            missing.push("Windows SDK".to_string());
        } else {
            println!("  [OK]   Windows SDK Libs: {}", versions.join(", "));
        }
    } else {
        println!("  [FAIL] Windows SDK not found at {}", sdk_path.display());
        missing.push("Windows SDK".to_string());
    }
}

#[cfg(not(windows))]
fn check_windows_sdks(_missing: &mut Vec<String>) {}

#[cfg(windows)]
fn dir_child_names(path: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(path) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

fn run_verify(root: &Path, cargo: &str, quick: bool, fix: bool) -> Result<(), String> {
    if fix {
        run_cargo_step(root, cargo, "Format workspace", &["fmt", "--all"], None)?;
    } else {
        run_cargo_step(
            root,
            cargo,
            "Check formatting",
            &["fmt", "--all", "--", "--check"],
            None,
        )?;
    }

    run_cargo_step(
        root,
        cargo,
        "Run Clippy",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        None,
    )?;

    run_cargo_step(root, cargo, "Run tests", &["test", "--workspace"], None)?;

    if !quick {
        run_cargo_step(
            root,
            cargo,
            "Build documentation",
            &["doc", "--workspace", "--no-deps"],
            Some(("RUSTDOCFLAGS", "-D warnings")),
        )?;
    }

    verify_architecture_boundaries(root, cargo)?;
    println!("All verification checks passed.");
    Ok(())
}

fn run_ui_capture(root: &Path, cargo: &str, extra_args: &[String]) -> Result<(), String> {
    let mut args = vec!["run", "-p", "penna-app", "--example", "ui_capture"];
    if !extra_args.is_empty() {
        args.push("--");
        for arg in extra_args {
            args.push(arg.as_str());
        }
    }
    run_cargo_step(root, cargo, "Capture headless UI snapshots", &args, None)
}

fn run_dist(root: &Path, cargo: &str) -> Result<(), String> {
    const MAX_RELEASE_BYTES: u64 = 25 * 1024 * 1024;
    run_release_check(root)?;
    run_cargo_step(
        root,
        cargo,
        "Build release binary",
        &["build", "--release", "-p", "penna-app"],
        None,
    )?;

    let exe_name = if cfg!(windows) { "penna.exe" } else { "penna" };
    let exe_path = root.join("target").join("release").join(exe_name);
    let meta = fs::metadata(&exe_path)
        .map_err(|err| format!("missing release binary {}: {err}", exe_path.display()))?;
    let size_bytes = meta.len();
    let size_mib = size_bytes as f64 / (1024.0 * 1024.0);
    println!(
        "  [OK]   Release binary size: {size_bytes} bytes ({size_mib:.2} MiB, budget < 25 MiB)"
    );
    if size_bytes >= MAX_RELEASE_BYTES {
        return Err(format!(
            "release binary {size_bytes} bytes exceeds 25 MiB PRD-01 budget"
        ));
    }

    let start = std::time::Instant::now();
    let smoke_out = Command::new(&exe_path)
        .current_dir(root)
        .arg("--smoke")
        .output()
        .map_err(|err| format!("failed to run --smoke on {}: {err}", exe_path.display()))?;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    if !smoke_out.status.success() {
        return Err(format!("release --smoke failed with {}", smoke_out.status));
    }
    let smoke_text = String::from_utf8_lossy(&smoke_out.stdout)
        .trim()
        .to_string();
    println!("  [OK]   Release --smoke ({elapsed_ms:.1} ms): {smoke_text}");

    let stage_dir = root
        .join("target")
        .join("dist")
        .join(format!("penna-{PKG_VERSION}-windows-x64"));
    if stage_dir.exists() {
        fs::remove_dir_all(&stage_dir)
            .map_err(|err| format!("failed to clean {}: {err}", stage_dir.display()))?;
    }
    fs::create_dir_all(&stage_dir)
        .map_err(|err| format!("failed to create {}: {err}", stage_dir.display()))?;

    fs::copy(&exe_path, stage_dir.join(exe_name))
        .map_err(|err| format!("failed to copy {exe_name}: {err}"))?;
    fs::copy(root.join("README.md"), stage_dir.join("README.md"))
        .map_err(|err| format!("failed to copy README.md: {err}"))?;
    for license in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let src = root.join(license);
        if src.is_file() {
            fs::copy(&src, stage_dir.join(license))
                .map_err(|err| format!("failed to copy {license}: {err}"))?;
        }
    }

    let assoc_script = root
        .join("packaging")
        .join("windows")
        .join("register-md-assoc.ps1");
    if assoc_script.exists() {
        fs::copy(&assoc_script, stage_dir.join("register-md-assoc.ps1"))
            .map_err(|err| format!("failed to copy register-md-assoc.ps1: {err}"))?;
    }

    let fonts_src = root.join("assets").join("fonts");
    if fonts_src.is_dir() {
        copy_dir_recursive(&fonts_src, &stage_dir.join("assets").join("fonts"))?;
    }

    println!(
        "  [OK]   Staged v{PKG_VERSION} release bundle -> {}",
        stage_dir.display()
    );
    build_windows_installer(root)?;
    build_windows_portable_zip(root, &stage_dir)?;
    write_sha256_sums(root)?;
    Ok(())
}

#[cfg(windows)]
fn build_windows_portable_zip(root: &Path, stage_dir: &Path) -> Result<(), String> {
    let dist_dir = root.join("target").join("dist");
    let portable_dir = dist_dir.join(format!("penna-{PKG_VERSION}-portable-x64"));
    if portable_dir.exists() {
        fs::remove_dir_all(&portable_dir)
            .map_err(|err| format!("failed to clean {}: {err}", portable_dir.display()))?;
    }
    copy_dir_recursive(stage_dir, &portable_dir)?;

    fs::write(portable_dir.join("penna.portable"), b"portable\n")
        .map_err(|err| format!("failed to write penna.portable: {err}"))?;
    let portable_note = format!(
        "\
Penna v{PKG_VERSION} — Portable Edition (Windows x64)\r\n\
==============================================\r\n\
1. Because `penna.portable` sits next to `penna.exe`, Penna stores `config.toml` and\r\n\
   custom `.ttf`/`.otf` fonts (`fonts\\`) inside this folder instead of `%APPDATA%\\Penna`.\r\n\
2. Extract anywhere and run `penna.exe` directly — zero installation required.\r\n\
3. Optional: run `powershell -ExecutionPolicy Bypass -File .\\register-md-assoc.ps1`\r\n\
   to associate `.md` / `.markdown` files with this portable copy for your user account.\r\n"
    );
    fs::write(portable_dir.join("README-PORTABLE.txt"), portable_note)
        .map_err(|err| format!("failed to write README-PORTABLE.txt: {err}"))?;

    let zip_path = dist_dir.join(format!("Penna-{PKG_VERSION}-Portable-x64.zip"));
    if zip_path.exists() {
        let _ = fs::remove_file(&zip_path);
    }
    let script = format!(
        "Compress-Archive -Path '{}' -DestinationPath '{}' -Force",
        portable_dir.join("*").display(),
        zip_path.display()
    );
    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()
        .map_err(|err| format!("failed to run PowerShell Compress-Archive: {err}"))?;
    if !status.success() {
        return Err(format!("Compress-Archive failed with status {status}"));
    }
    if let Ok(meta) = fs::metadata(&zip_path) {
        let bytes = meta.len();
        #[allow(clippy::cast_precision_loss)]
        let mib = bytes as f64 / (1024.0 * 1024.0);
        println!(
            "  [OK]   Built Portable ZIP -> {} ({bytes} bytes, {mib:.2} MiB)",
            zip_path.display()
        );
    }
    Ok(())
}

#[cfg(not(windows))]
fn build_windows_portable_zip(_root: &Path, _stage_dir: &Path) -> Result<(), String> {
    Ok(())
}

fn write_sha256_sums(root: &Path) -> Result<(), String> {
    let dist_dir = root.join("target").join("dist");
    let installer_name = format!("Penna-{PKG_VERSION}-Setup-x64.exe");
    let portable_name = format!("Penna-{PKG_VERSION}-Portable-x64.zip");
    let exe_rel = format!("penna-{PKG_VERSION}-windows-x64/penna.exe");
    let candidates = [
        (installer_name.as_str(), dist_dir.join(&installer_name)),
        (portable_name.as_str(), dist_dir.join(&portable_name)),
        (
            exe_rel.as_str(),
            dist_dir
                .join(format!("penna-{PKG_VERSION}-windows-x64"))
                .join("penna.exe"),
        ),
    ];
    let mut lines = Vec::new();
    for (label, path) in candidates {
        if path.is_file() {
            let bytes = fs::read(&path)
                .map_err(|err| format!("failed to read {} for SHA-256: {err}", path.display()))?;
            lines.push(format!("{}  {label}", sha256_hex(&bytes)));
        }
    }
    if lines.is_empty() {
        return Ok(());
    }
    let sums_path = dist_dir.join("SHA256SUMS.txt");
    let body = format!("{}\n", lines.join("\n"));
    fs::write(&sums_path, body)
        .map_err(|err| format!("failed to write {}: {err}", sums_path.display()))?;
    println!("  [OK]   Wrote checksums -> {}", sums_path.display());
    Ok(())
}

fn run_release_check(root: &Path) -> Result<(), String> {
    println!("==> Check release metadata & packaging hygiene (v{PKG_VERSION})");
    let mut failures = Vec::new();

    let iss_rel = "packaging/windows/penna.iss";
    let iss_path = root.join(iss_rel);
    match fs::read(&iss_path) {
        Ok(bytes) => {
            if has_utf8_bom(&bytes) {
                println!("  [OK]   {iss_rel}: UTF-8 BOM (EF BB BF) present");
            } else {
                failures.push(format!(
                    "{iss_rel} is missing required UTF-8 BOM (EF BB BF) for CJK [CustomMessages]"
                ));
            }
            let text = String::from_utf8_lossy(&bytes);
            if iss_has_version_define(&text, PKG_VERSION) {
                println!("  [OK]   {iss_rel}: #define MyAppVersion \"{PKG_VERSION}\"");
            } else {
                failures.push(format!(
                    "{iss_rel} does not contain #define MyAppVersion \"{PKG_VERSION}\""
                ));
            }
        }
        Err(err) => failures.push(format!("failed to read {iss_rel}: {err}")),
    }

    let changelog_rel = "CHANGELOG.md";
    match fs::read_to_string(root.join(changelog_rel)) {
        Ok(text) => {
            if changelog_has_version_heading(&text, PKG_VERSION) {
                println!("  [OK]   {changelog_rel}: contains ## [{PKG_VERSION}]");
            } else {
                failures.push(format!(
                    "{changelog_rel} is missing heading starting with ## [{PKG_VERSION}]"
                ));
            }
        }
        Err(err) => failures.push(format!("failed to read {changelog_rel}: {err}")),
    }

    for readme_rel in [
        "README.md",
        "docs/i18n/README.ko.md",
        "docs/i18n/README.ja.md",
        "docs/i18n/README.zh-CN.md",
    ] {
        match fs::read_to_string(root.join(readme_rel)) {
            Ok(text) => {
                if readme_has_release_artifacts(&text, PKG_VERSION) {
                    println!(
                        "  [OK]   {readme_rel}: references Penna-{PKG_VERSION}-Setup-x64.exe & Portable-x64.zip"
                    );
                } else {
                    failures.push(format!(
                        "{readme_rel} is missing Penna-{PKG_VERSION}-Setup-x64.exe or Penna-{PKG_VERSION}-Portable-x64.zip"
                    ));
                }
            }
            Err(err) => failures.push(format!("failed to read {readme_rel}: {err}")),
        }
    }

    if failures.is_empty() {
        println!("  [OK]   Release metadata & BOM hygiene verified for v{PKG_VERSION}.");
        Ok(())
    } else {
        for failure in &failures {
            eprintln!("  [FAIL] {failure}");
        }
        Err("release pre-flight check failed".to_string())
    }
}

fn has_utf8_bom(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xEF, 0xBB, 0xBF])
}

fn iss_has_version_define(content: &str, version: &str) -> bool {
    let expected = format!("#define MyAppVersion \"{version}\"");
    content
        .trim_start_matches('\u{feff}')
        .lines()
        .any(|line| line.trim() == expected)
}

fn changelog_has_version_heading(content: &str, version: &str) -> bool {
    let expected_prefix = format!("## [{version}]");
    content
        .trim_start_matches('\u{feff}')
        .lines()
        .any(|line| line.trim_start().starts_with(&expected_prefix))
}

fn readme_has_release_artifacts(content: &str, version: &str) -> bool {
    let installer = format!("Penna-{version}-Setup-x64.exe");
    let portable = format!("Penna-{version}-Portable-x64.zip");
    content.contains(&installer) && content.contains(&portable)
}

#[cfg(windows)]
enum InnoCompiler {
    Found(PathBuf),
    OnlyV6Detected(PathBuf),
    Missing,
}

#[cfg(windows)]
fn build_windows_installer(root: &Path) -> Result<(), String> {
    let iss_path = root.join("packaging").join("windows").join("penna.iss");
    if !iss_path.is_file() {
        return Ok(());
    }

    let iscc = match find_inno_compiler() {
        InnoCompiler::Found(path) => path,
        InnoCompiler::OnlyV6Detected(v6_path) => {
            return Err(format!(
                "detected Inno Setup 6 at {}, but {} requires Inno Setup 7.1+ (install via `winget install --id JRSoftware.InnoSetup.7`)",
                v6_path.display(),
                iss_path.display()
            ));
        }
        InnoCompiler::Missing => {
            if env::var_os("GITHUB_ACTIONS").is_some() {
                return Err(format!(
                    "Inno Setup 7 (ISCC.exe) not found in CI environment ({})",
                    iss_path.display()
                ));
            }
            println!(
                "  [INFO] Inno Setup 7 (ISCC.exe) not found; skipping installer build ({})",
                iss_path.display()
            );
            return Ok(());
        }
    };

    println!("==> Build Windows installer ({})", iscc.display());
    let status = Command::new(&iscc)
        .current_dir(root)
        .arg("-qp")
        .arg(format!("/DMyAppVersion={PKG_VERSION}"))
        .arg(&iss_path)
        .status()
        .map_err(|err| format!("failed to run {}: {err}", iscc.display()))?;
    if !status.success() {
        return Err(format!("ISCC failed with status {status}"));
    }

    let installer_path = root
        .join("target")
        .join("dist")
        .join(format!("Penna-{PKG_VERSION}-Setup-x64.exe"));
    if let Ok(meta) = fs::metadata(&installer_path) {
        let bytes = meta.len();
        #[allow(clippy::cast_precision_loss)]
        let mib = bytes as f64 / (1024.0 * 1024.0);
        println!(
            "  [OK]   Built Windows installer -> {} ({bytes} bytes, {mib:.2} MiB)",
            installer_path.display()
        );
    }
    Ok(())
}

#[cfg(windows)]
fn find_inno_compiler() -> InnoCompiler {
    if let Some(env_path) = env::var_os("ISCC_PATH") {
        let path = PathBuf::from(env_path);
        if path.is_file() {
            return InnoCompiler::Found(path);
        }
    }
    for candidate in [
        r"C:\Program Files\Inno Setup 7\ISCC.exe",
        r"C:\Program Files (x86)\Inno Setup 7\ISCC.exe",
    ] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return InnoCompiler::Found(path);
        }
    }
    if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
        let user_iscc7 = PathBuf::from(local_app_data)
            .join("Programs")
            .join("Inno Setup 7")
            .join("ISCC.exe");
        if user_iscc7.is_file() {
            return InnoCompiler::Found(user_iscc7);
        }
    }
    if let Ok(out) = Command::new("ISCC.exe").arg("-?").output() {
        let text = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        if out.status.success() && text.contains("Inno Setup 7") {
            return InnoCompiler::Found(PathBuf::from("ISCC.exe"));
        }
        if text.contains("Inno Setup 6") {
            return InnoCompiler::OnlyV6Detected(PathBuf::from("ISCC.exe"));
        }
    }
    let iscc6 = PathBuf::from(r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe");
    if iscc6.is_file() {
        return InnoCompiler::OnlyV6Detected(iscc6);
    }
    InnoCompiler::Missing
}

#[cfg(not(windows))]
fn build_windows_installer(_root: &Path) -> Result<(), String> {
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|err| format!("failed to create {}: {err}", dst.display()))?;
    let entries =
        fs::read_dir(src).map_err(|err| format!("failed to read {}: {err}", src.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else if path.is_file() {
            fs::copy(&path, &target)
                .map_err(|err| format!("failed to copy {}: {err}", path.display()))?;
        }
    }
    Ok(())
}

fn run_cargo_step(
    root: &Path,
    cargo: &str,
    label: &str,
    args: &[&str],
    extra_env: Option<(&str, &str)>,
) -> Result<(), String> {
    println!("==> {label} ({cargo} {})", args.join(" "));
    let mut command = Command::new(cargo);
    command
        .current_dir(root)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    if let Some((key, value)) = extra_env {
        command.env(key, value);
    }

    let status = command
        .status()
        .map_err(|err| format!("failed to run {label}: {err}"))?;
    if !status.success() {
        return Err(format!("{label} failed with status {status}"));
    }
    Ok(())
}

fn verify_architecture_boundaries(root: &Path, cargo: &str) -> Result<(), String> {
    println!("==> Check architecture boundaries (TECH-02)");
    let mut violations = Vec::new();

    for rule in DOMAIN_BOUNDARIES {
        let output = Command::new(cargo)
            .current_dir(root)
            .args([
                "tree",
                "-p",
                rule.crate_name,
                "--edges",
                "all",
                "--prefix",
                "none",
            ])
            .output()
            .map_err(|err| format!("failed to run cargo tree for {}: {err}", rule.crate_name))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "cargo tree failed for {}: {stderr}",
                rule.crate_name
            ));
        }

        let tree_text = String::from_utf8_lossy(&output.stdout);
        for dep in find_forbidden_deps(rule.crate_name, &tree_text, rule.forbidden_deps) {
            violations.push(format!(
                "forbidden dependency: {} -> {dep}",
                rule.crate_name
            ));
        }

        let lib_path = root.join(rule.lib_rel_path);
        match fs::read_to_string(&lib_path) {
            Ok(content) => {
                if !content.contains("#![forbid(unsafe_code)]") {
                    violations.push(format!(
                        "missing #![forbid(unsafe_code)] in {}",
                        rule.lib_rel_path
                    ));
                }
            }
            Err(err) => {
                violations.push(format!("failed to read {}: {err}", rule.lib_rel_path));
            }
        }
    }

    if violations.is_empty() {
        println!("  [OK]   All crate dependency boundaries and unsafe_code guards verified.");
        Ok(())
    } else {
        for violation in &violations {
            eprintln!("  [FAIL] {violation}");
        }
        Err("architecture boundary guard failed".to_string())
    }
}

fn extract_tree_crate_name(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('[') {
        return None;
    }
    trimmed.split_whitespace().next()
}

fn find_forbidden_deps<'a>(
    root_crate: &str,
    tree_output: &'a str,
    forbidden: &[&str],
) -> Vec<&'a str> {
    let mut found = Vec::new();
    for line in tree_output.lines() {
        let Some(dep_name) = extract_tree_crate_name(line) else {
            continue;
        };
        if dep_name == root_crate {
            continue;
        }
        if forbidden.contains(&dep_name) && !found.contains(&dep_name) {
            found.push(dep_name);
        }
    }
    found
}

fn sha256_hex(data: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let (chunks, _) = msg.as_chunks::<64>();
    for chunk in chunks {
        sha256_compress(&mut state, chunk);
    }

    let mut hex = String::with_capacity(64);
    for word in state {
        let _ = write!(hex, "{word:08x}");
    }
    hex
}

#[allow(clippy::many_single_char_names)]
fn sha256_compress(state: &mut [u32; 8], chunk: &[u8; 64]) {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];

    let mut schedule = [0u32; 64];
    let (words, _) = chunk.as_chunks::<4>();
    for (i, word) in words.iter().enumerate() {
        schedule[i] = u32::from_be_bytes(*word);
    }
    for i in 16..64 {
        let s0 = schedule[i - 15].rotate_right(7)
            ^ schedule[i - 15].rotate_right(18)
            ^ (schedule[i - 15] >> 3);
        let s1 = schedule[i - 2].rotate_right(17)
            ^ schedule[i - 2].rotate_right(19)
            ^ (schedule[i - 2] >> 10);
        schedule[i] = schedule[i - 16]
            .wrapping_add(s0)
            .wrapping_add(schedule[i - 7])
            .wrapping_add(s1);
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K[i])
            .wrapping_add(schedule[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);

        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

#[cfg(test)]
mod tests {
    use super::{
        changelog_has_version_heading, extract_tree_crate_name, find_forbidden_deps, has_utf8_bom,
        iss_has_version_define, readme_has_release_artifacts, sha256_hex,
    };

    #[test]
    fn tree_parser_skips_headers_and_detects_forbidden_deps() {
        let sample = "\
penna-core v0.1.0 (C:\\penna\\crates\\penna-core)
[dev-dependencies]
tempfile v3.15.0
";
        assert_eq!(extract_tree_crate_name("[dev-dependencies]"), None);
        assert_eq!(
            extract_tree_crate_name("tempfile v3.15.0"),
            Some("tempfile")
        );
        assert_eq!(
            find_forbidden_deps("penna-core", sample, &["tempfile", "gpui"]),
            vec!["tempfile"]
        );
    }

    #[test]
    fn sha256_matches_nist_abc_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn release_check_helpers_validate_bom_and_versions() {
        assert!(has_utf8_bom(&[0xEF, 0xBB, 0xBF, b';']));
        assert!(!has_utf8_bom(b"; Penna"));

        let iss =
            "\u{feff}; comment\n#ifndef MyAppVersion\n  #define MyAppVersion \"1.1.0\"\n#endif\n";
        assert!(iss_has_version_define(iss, "1.1.0"));
        assert!(!iss_has_version_define(iss, "1.2.0"));

        let changelog = "# Changelog\n\n## [Unreleased]\n\n## [1.1.0] - 2026-12-18\n";
        assert!(changelog_has_version_heading(changelog, "1.1.0"));
        assert!(!changelog_has_version_heading(changelog, "1.0.1"));

        let readme = "Get `Penna-1.1.0-Setup-x64.exe` or `Penna-1.1.0-Portable-x64.zip`.";
        assert!(readme_has_release_artifacts(readme, "1.1.0"));
        assert!(!readme_has_release_artifacts(
            "Get `Penna-1.1.0-Setup-x64.exe`.",
            "1.1.0"
        ));
    }
}

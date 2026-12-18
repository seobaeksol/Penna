use std::thread;
use std::time::Duration;

use penna_fs::{
    AppConfig, DocumentWatcher, ExternalChangeEvent, LanguageSetting, ReadableWidth, ReloadPolicy,
    TabScrollbarMode, ThemeSetting, TitlebarStyle, atomic_write, decide_reload, read_document,
    save_asset_image,
};
use tempfile::tempdir;

#[test]
fn atomic_write_and_read_round_trip() -> Result<(), String> {
    let dir = tempdir().map_err(|e| e.to_string())?;
    let path = dir.path().join("note.md");

    let body = "# Penna\r\n한글 본문\r\n";
    let written_hash = atomic_write(&path, body.as_bytes()).map_err(|e| e.to_string())?;
    let snap = read_document(&path).map_err(|e| e.to_string())?;

    assert_eq!(snap.content, body);
    assert_eq!(snap.hash, written_hash);
    Ok(())
}

#[test]
fn watcher_ignores_self_writes_and_emits_external_changes() -> Result<(), String> {
    let dir = tempdir().map_err(|e| e.to_string())?;
    let path = dir.path().join("watched.md");
    atomic_write(&path, b"initial").map_err(|e| e.to_string())?;

    let watcher = DocumentWatcher::watch(&path).map_err(|e| e.to_string())?;
    thread::sleep(Duration::from_millis(80));

    // Self-write must be suppressed by last_self_write_hash
    watcher
        .atomic_write_tracked(b"self-saved content")
        .map_err(|e| e.to_string())?;
    let echo = watcher.recv_timeout(Duration::from_millis(450));
    assert!(
        echo.is_none(),
        "expected self-write to be filtered, got {echo:?}"
    );

    // Genuine external edit (simulating an AI agent modifying the file)
    atomic_write(&path, b"agent updated content").map_err(|e| e.to_string())?;
    let event = watcher
        .recv_timeout(Duration::from_secs(3))
        .ok_or_else(|| "timed out waiting for external change event".to_string())?;

    match event {
        ExternalChangeEvent::Modified { content, .. } => {
            assert_eq!(content, "agent updated content");
        }
        other => return Err(format!("expected Modified event, got {other:?}")),
    }

    assert_eq!(decide_reload(false), ReloadPolicy::AutoReload);
    assert_eq!(decide_reload(true), ReloadPolicy::ConflictBanner);
    Ok(())
}

#[test]
fn asset_image_saves_with_forward_slashes_and_collision_safety() -> Result<(), String> {
    let dir = tempdir().map_err(|e| e.to_string())?;
    let doc_path = dir.path().join("spec.md");
    atomic_write(&doc_path, b"# Spec").map_err(|e| e.to_string())?;

    let first =
        save_asset_image(&doc_path, "assets", "png", &[1, 2, 3, 4]).map_err(|e| e.to_string())?;
    let second =
        save_asset_image(&doc_path, "assets", ".PNG", &[5, 6, 7, 8]).map_err(|e| e.to_string())?;

    assert!(first.absolute_path.exists());
    assert!(second.absolute_path.exists());
    assert_ne!(first.absolute_path, second.absolute_path);
    assert!(first.markdown_rel_path.starts_with("assets/pasted-"));
    assert!(
        std::path::Path::new(&second.markdown_rel_path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    );
    Ok(())
}

#[test]
fn config_toml_round_trip_and_clamping() -> Result<(), String> {
    let dir = tempdir().map_err(|e| e.to_string())?;
    let cfg_path = dir.path().join("config.toml");

    let def = AppConfig::default();
    assert_eq!(def.language, LanguageSetting::System);
    assert_eq!(def.tab_scrollbar, TabScrollbarMode::Hidden);
    assert_eq!(def.titlebar_style, TitlebarStyle::Compact);

    let mut cfg = AppConfig {
        language: LanguageSetting::Ko,
        theme: ThemeSetting::Dark,
        readable_width: ReadableWidth::Wide,
        prose_font: "Gowun Batang".to_string(),
        mono_font: "   ".to_string(),
        font_size_px: 99,
        line_height: 0.5,
        show_code_line_numbers: true,
        tab_scrollbar: TabScrollbarMode::Thin,
        titlebar_style: TitlebarStyle::Native,
        assets_dir: "images".to_string(),
        window_width: 1440,
        window_height: 900,
        last_workspace: None,
        recent_workspaces: Vec::new(),
        recent_files: vec![dir.path().join("a.md")],
    };
    cfg.record_recent_workspace(dir.path().join("ws1"));
    cfg.record_recent_workspace(dir.path().join("ws2"));
    cfg.record_recent_workspace(dir.path().join("ws1"));
    cfg.record_recent_file(dir.path().join("b.md"));
    cfg.record_recent_file(dir.path().join("a.md"));
    cfg.save_to(&cfg_path).map_err(|e| e.to_string())?;

    let loaded = AppConfig::load_from(&cfg_path).map_err(|e| e.to_string())?;
    assert_eq!(loaded.language, LanguageSetting::Ko);
    assert_eq!(loaded.theme, ThemeSetting::Dark);
    assert_eq!(loaded.readable_width, ReadableWidth::Wide);
    assert_eq!(loaded.readable_width.max_width_px(), Some(960));
    assert_eq!(loaded.prose_font, "Gowun Batang");
    assert_eq!(loaded.mono_font, penna_fs::DEFAULT_MONO_FONT);
    assert_eq!(loaded.font_size_px, 22);
    assert!((loaded.line_height - 1.5).abs() < f32::EPSILON);
    assert!(loaded.show_code_line_numbers);
    assert_eq!(loaded.tab_scrollbar, TabScrollbarMode::Thin);
    assert_eq!(loaded.titlebar_style, TitlebarStyle::Native);
    assert_eq!(loaded.assets_dir, "images");
    assert_eq!(loaded.window_width, 1440);
    assert_eq!(loaded.window_height, 900);
    assert_eq!(loaded.last_workspace, Some(dir.path().join("ws1")));
    assert_eq!(loaded.recent_workspaces.len(), 2);
    assert_eq!(loaded.recent_workspaces[0], dir.path().join("ws1"));
    assert_eq!(loaded.recent_files.len(), 2);
    assert_eq!(loaded.recent_files[0], dir.path().join("a.md"));
    assert_eq!(AppConfig::config_path_for_portable_root(dir.path()), None);
    std::fs::write(dir.path().join("penna.portable"), b"").map_err(|e| e.to_string())?;
    assert_eq!(
        AppConfig::config_path_for_portable_root(dir.path()),
        Some(dir.path().join("config.toml"))
    );

    // Omitting `language` in an older config.toml preserves LanguageSetting::System default.
    let legacy_path = dir.path().join("legacy.toml");
    std::fs::write(&legacy_path, "theme = \"dark\"\n").map_err(|e| e.to_string())?;
    let legacy = AppConfig::load_from(&legacy_path).map_err(|e| e.to_string())?;
    assert_eq!(legacy.language, LanguageSetting::System);

    for (raw, expected) in [
        ("en", LanguageSetting::En),
        ("ko", LanguageSetting::Ko),
        ("ja", LanguageSetting::Ja),
        ("zh-cn", LanguageSetting::ZhCn),
    ] {
        let p = dir.path().join(format!("lang-{raw}.toml"));
        std::fs::write(&p, format!("language = \"{raw}\"\n")).map_err(|e| e.to_string())?;
        let parsed = AppConfig::load_from(&p).map_err(|e| e.to_string())?;
        assert_eq!(parsed.language, expected);
    }
    Ok(())
}

#[test]
fn workspace_scan_filters_ignored_dirs_and_fuzzy_scores() -> Result<(), String> {
    let dir = tempdir().map_err(|e| e.to_string())?;
    let docs = dir.path().join("docs");
    let git = dir.path().join(".git");
    let target = dir.path().join("target");
    std::fs::create_dir_all(&docs).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&git).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;

    std::fs::write(dir.path().join("README.md"), "# Root").map_err(|e| e.to_string())?;
    std::fs::write(docs.join("spec.md"), "# Spec").map_err(|e| e.to_string())?;
    std::fs::write(git.join("ignored.md"), "# Ignored").map_err(|e| e.to_string())?;
    std::fs::write(target.join("ignored.md"), "# Ignored").map_err(|e| e.to_string())?;

    let entries = penna_fs::scan_workspace_markdown(dir.path()).map_err(|e| e.to_string())?;
    assert!(
        entries
            .iter()
            .any(|e| e.rel_path == "README.md" && !e.is_dir)
    );
    assert!(entries.iter().any(|e| e.rel_path == "docs" && e.is_dir));
    assert!(
        entries
            .iter()
            .any(|e| e.rel_path == "docs/spec.md" && !e.is_dir)
    );
    assert!(!entries.iter().any(|e| e.rel_path.contains("ignored.md")));

    let exact_hit = penna_fs::fuzzy_score("spec", "docs/spec.md");
    let miss = penna_fs::fuzzy_score("zzz", "docs/spec.md");
    assert!(exact_hit.is_some());
    assert!(miss.is_none());
    Ok(())
}

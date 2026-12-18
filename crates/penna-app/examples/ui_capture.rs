//! Headless visual verification runner for `penna-app` using `iced_test::Simulator`.
//!
//! Renders canonical `kitchen-sink.md` viewports (Dark, Light, scrolled sections, and Split mode)
//! into PNG files under `target/ui-captures/` (or `--out <dir>`) and validates basic UI clicks.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use iced::{Event, Point, Settings, Size, mouse};
use iced_test::Simulator;
use penna_app::{
    AppMode, LanguageSetting, Message, PennaApp, SettingsSection, active_font_bytes,
    active_sans_font, app_theme, view,
};

struct CaptureConfig {
    out_dir: PathBuf,
    fixture: PathBuf,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ui_capture error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let config = parse_args()?;
    if !config.fixture.exists() {
        return Err(format!("fixture not found: {}", config.fixture.display()));
    }

    prepare_output_dir(&config.out_dir)?;

    let (mut app, _) = PennaApp::boot(Some(config.fixture.clone()));
    app.set_persist_config(false);
    let _ = app.update(Message::SetLanguage(LanguageSetting::En));
    if !app.is_dark() {
        let _ = app.update(Message::ToggleTheme);
    }
    app.wait_for_pending_assets(Duration::from_secs(15));

    capture_reader_dark_sequence(&app, &config.out_dir)?;

    // Capture Light mode Alerts & Table view.
    let _ = app.update(Message::ToggleTheme);
    app.wait_for_pending_assets(Duration::from_secs(15));
    capture_reader_light(&app, &config.out_dir)?;

    // Capture Split mode (Dark) view.
    let _ = app.update(Message::ToggleTheme);
    let _ = app.update(Message::SwitchMode(AppMode::Split));
    app.wait_for_pending_assets(Duration::from_secs(15));
    capture_split_dark(&app, &config.out_dir)?;

    // Capture Settings modal (Typography) + Gowun Batang (Serif) + D2Coding in Reader Dark mode.
    let _ = app.update(Message::SwitchMode(AppMode::Reader));
    let _ = app.update(Message::OpenSettingsSection(SettingsSection::Typography));
    let _ = app.update(Message::SelectProseFont("Gowun Batang".to_string()));
    let _ = app.update(Message::SelectMonoFont("D2Coding".to_string()));
    capture_settings_typography(&app, &config.out_dir)?;

    // Reset to default fonts & close Settings modal, then capture v1.0 Workspace + Multi-Tab.
    let _ = app.update(Message::SelectProseFont("Pretendard".to_string()));
    let _ = app.update(Message::SelectMonoFont("JetBrains Mono".to_string()));
    let _ = app.update(Message::CloseModal);
    let _ = app.update(Message::OpenWorkspaceFile(PathBuf::from("README.md")));
    let _ = app.update(Message::SelectTab(0));
    let _ = app.update(Message::ToggleSidebar);
    capture_v1_workspace_tabs(&app, &config.out_dir)?;

    // Capture v1.0 Live Hybrid Mode with active Table Helper controls.
    let _ = app.update(Message::ToggleSidebar);
    let _ = app.update(Message::SwitchMode(AppMode::Live));
    if let Some(table_idx) = app.first_table_block_index() {
        let _ = app.update(Message::StartLiveBlockEdit(table_idx));
    }
    capture_v1_live_hybrid(&app, &config.out_dir)?;

    // Capture v1.0 Ctrl+P Quick Open fuzzy modal.
    let _ = app.update(Message::SwitchMode(AppMode::Reader));
    let _ = app.update(Message::OpenQuickOpen);
    let _ = app.update(Message::QuickOpenQueryChanged("prd".to_string()));
    capture_v1_quick_open(&app, &config.out_dir)?;

    // Capture v1.0 Start / Welcome screen.
    let _ = app.update(Message::CloseModal);
    let _ = app.update(Message::ShowWelcome);
    capture_v1_welcome(&app, &config.out_dir)?;

    // Capture v1.0 Tab Bar Overflow "..." popover, bottom-left Hamburger menu, and Width popover.
    let _ = app.update(Message::SelectTab(0));
    for extra in [
        "AGENTS.md",
        "CHANGELOG.md",
        "docs/prd/01-product-overview.md",
        "docs/prd/02-functional-spec.md",
        "docs/prd/03-ux-and-design-spec.md",
        "docs/tech/01-tech-stack-evaluation.md",
    ] {
        let p = PathBuf::from(extra);
        if p.exists() {
            let _ = app.update(Message::OpenWorkspaceFile(p));
        }
    }
    let _ = app.update(Message::ToggleTabOverflowMenu);
    capture_v1_tab_overflow(&app, &config.out_dir)?;

    let _ = app.update(Message::ClosePopup);
    let _ = app.update(Message::ToggleHamburgerMenu);
    capture_v1_hamburger_menu(&app, &config.out_dir)?;

    let _ = app.update(Message::ClosePopup);
    let _ = app.update(Message::ToggleWidthMenu);
    capture_v1_width_popover(&app, &config.out_dir)?;

    let _ = app.update(Message::ClosePopup);
    let _ = app.update(Message::OpenSettingsSection(SettingsSection::Appearance));
    let _ = app.update(Message::SetLanguage(LanguageSetting::Ko));
    save_snapshot(
        &mut simulator_for(&app),
        &app,
        &config.out_dir,
        "17-i18n-ko-settings",
    )?;

    let _ = app.update(Message::SetLanguage(LanguageSetting::Ja));
    save_snapshot(
        &mut simulator_for(&app),
        &app,
        &config.out_dir,
        "18-i18n-ja-settings",
    )?;

    let _ = app.update(Message::SetLanguage(LanguageSetting::ZhCn));
    save_snapshot(
        &mut simulator_for(&app),
        &app,
        &config.out_dir,
        "19-i18n-zh-cn-settings",
    )?;

    println!(
        "UI capture complete -> {} (19 screenshots + Split click verified)",
        config.out_dir.display()
    );
    Ok(())
}

fn parse_args() -> Result<CaptureConfig, String> {
    let mut out_dir = PathBuf::from("target/ui-captures");
    let mut fixture = PathBuf::from("tests/fixtures/kitchen-sink.md");
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing directory path after --out".to_string())?;
                out_dir = PathBuf::from(value);
            }
            "--help" | "-h" => {
                println!("Usage: ui_capture [--out <dir>] [<fixture.md>]");
                std::process::exit(0);
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option: {flag}"));
            }
            path => {
                fixture = PathBuf::from(path);
            }
        }
    }

    Ok(CaptureConfig { out_dir, fixture })
}

fn prepare_output_dir(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir)
        .map_err(|err| format!("failed to create {}: {err}", out_dir.display()))?;

    let entries = fs::read_dir(out_dir)
        .map_err(|err| format!("failed to read {}: {err}", out_dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("png") {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

fn simulator_for(app: &PennaApp) -> Simulator<'_, Message> {
    let settings = Settings {
        default_font: active_sans_font(app),
        fonts: active_font_bytes(app),
        ..Settings::default()
    };
    Simulator::with_size(settings, Size::new(1280.0, 820.0), view(app))
}

fn save_snapshot(
    ui: &mut Simulator<'_, Message>,
    app: &PennaApp,
    out_dir: &Path,
    stem: &str,
) -> Result<(), String> {
    let theme = app_theme(app);
    let snap = ui
        .snapshot(&theme)
        .map_err(|err| format!("snapshot failed for {stem}: {err}"))?;
    let target = out_dir.join(format!("{stem}.png"));
    let matched = snap
        .matches_image(&target)
        .map_err(|err| format!("failed to save {stem}: {err}"))?;
    if !matched {
        return Err(format!("unexpected snapshot mismatch writing {stem}"));
    }
    println!("  captured {stem}");
    Ok(())
}

fn scroll_doc(ui: &mut Simulator<'_, Message>, delta_y: f32) {
    ui.point_at(Point::new(500.0, 420.0));
    let _ = ui.simulate([Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: delta_y },
    })]);
}

fn capture_reader_dark_sequence(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "01-reader-dark-top")?;

    scroll_doc(&mut ui, -560.0);
    save_snapshot(&mut ui, app, out_dir, "02-reader-dark-alerts")?;

    scroll_doc(&mut ui, -580.0);
    save_snapshot(&mut ui, app, out_dir, "03-reader-dark-table-tasks")?;

    scroll_doc(&mut ui, -720.0);
    save_snapshot(&mut ui, app, out_dir, "04-reader-dark-code-math")?;

    scroll_doc(&mut ui, -920.0);
    save_snapshot(&mut ui, app, out_dir, "05-reader-dark-mermaid")?;

    scroll_doc(&mut ui, -1350.0);
    save_snapshot(&mut ui, app, out_dir, "06-reader-dark-carousel")?;

    // Verify top-bar interactive click behavior without altering captured views.
    ui.click("Split")
        .map_err(|err| format!("failed clicking Split button: {err}"))?;
    let emitted: Vec<Message> = ui.into_messages().collect();
    let clicked_split = emitted
        .iter()
        .any(|msg| matches!(msg, Message::SwitchMode(AppMode::Split)));
    if !clicked_split {
        return Err("clicking 'Split' button did not emit Message::SwitchMode(Split)".to_string());
    }

    Ok(())
}

fn capture_reader_light(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    scroll_doc(&mut ui, -560.0);
    save_snapshot(&mut ui, app, out_dir, "07-reader-light-alerts")
}

fn capture_split_dark(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "08-split-dark")
}

fn capture_settings_typography(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "09-settings-typography-dark")
}

fn capture_v1_workspace_tabs(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "10-v1-workspace-tabs-dark")
}

fn capture_v1_live_hybrid(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    scroll_doc(&mut ui, -1100.0);
    save_snapshot(&mut ui, app, out_dir, "11-v1-live-hybrid-dark")
}

fn capture_v1_quick_open(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "12-v1-quick-open-dark")
}

fn capture_v1_welcome(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "13-v1-welcome-start-dark")
}

fn capture_v1_tab_overflow(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "14-v1-tab-overflow-dark")
}

fn capture_v1_hamburger_menu(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "15-v1-hamburger-menu-dark")
}

fn capture_v1_width_popover(app: &PennaApp, out_dir: &Path) -> Result<(), String> {
    let mut ui = simulator_for(app);
    save_snapshot(&mut ui, app, out_dir, "16-v1-width-popover-dark")
}

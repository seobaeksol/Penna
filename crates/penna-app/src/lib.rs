//! Native desktop shell library for Penna (`iced 0.14.0` per `ADR-01` fallback).
//!
//! Wires `penna-core`, `penna-editor`, `penna-render`, and `penna-fs`
//! into the native GPU-accelerated (`wgpu` / `tiny-skia`) UI layer.

mod chrome;
mod fonts;
mod i18n;
mod image_bridge;
mod render_doc;
mod state;
mod tabs;
mod theme;

use std::borrow::Cow;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use iced::border;
use iced::keyboard;
use iced::widget::{
    button, column, container, mouse_area, row, rule, space, stack, text, text_editor, text_input,
};
use iced::window;
use iced::{Alignment, Border, Element, Font, Length, Size, Subscription, Theme};
use penna_editor::SlashCommand;
use penna_fs::TitlebarStyle;

use crate::chrome::{
    render_hamburger_menu_popup, render_lightbox_modal, render_quick_open_modal, render_search_bar,
    render_settings_modal, render_sidebar, render_tab_bar, render_tab_overflow_popup,
    render_unsaved_confirm_modal, render_welcome_body, render_width_menu_popup,
};
use crate::render_doc::{render_document, render_live_document, render_toc_panel};
use crate::state::{ActiveTopBar, ModalOverlay, PopupOverlay};
use crate::theme::{
    PennaTheme, ghost_button_style, outline_button_style, status_bar_button_style,
    subtle_rule_style,
};

pub use fonts::default_sans_font as font_sans;
pub use penna_fs::LanguageSetting;
pub use state::{AppMode, Message, PennaApp, SettingsSection};

/// Returns a human-readable summary of all wired workspace crates for smoke checks.
pub fn bootstrap_summary() -> String {
    format!(
        "Penna {} workspace ready: [{}, {}, {}, {}] + iced (ADR-01)",
        env!("CARGO_PKG_VERSION"),
        penna_core::CRATE_ID,
        penna_editor::CRATE_ID,
        penna_render::CRATE_ID,
        penna_fs::CRATE_ID,
    )
}

/// Returns font file bytes for the active prose/mono presets and user custom font directory.
pub fn active_font_bytes(app: &PennaApp) -> Vec<Cow<'static, [u8]>> {
    app.active_font_bytes()
}

/// Returns the active sans-serif `iced::Font` resolved from `PennaApp`.
pub fn active_sans_font(app: &PennaApp) -> Font {
    app.active_sans_font()
}

/// Runs the native Penna desktop application from CLI arguments.
pub fn run_cli() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--smoke" || a == "--version") {
        println!("{}", bootstrap_summary());
        return ExitCode::SUCCESS;
    }

    tracing_subscriber::fmt().try_init().ok();

    let default_cfg = penna_fs::AppConfig::default_config_path()
        .and_then(|p| penna_fs::AppConfig::load_from(&p).ok())
        .unwrap_or_default();

    let debug_ime = args.iter().any(|a| a == "--debug-ime");
    let initial_path = args
        .into_iter()
        .find(|a| !a.starts_with('-'))
        .map(PathBuf::from);
    let window_settings = build_window_settings(&default_cfg);
    let mut app_builder = iced::application(
        move || PennaApp::boot_with_options(initial_path.clone(), debug_ime),
        PennaApp::update,
        view,
    )
    .title(title)
    .theme(app_theme)
    .subscription(subscription)
    .window(window_settings)
    .exit_on_close_request(false)
    .default_font(font_sans());

    for bytes in fonts::load_preset_font_bytes(&default_cfg.prose_font)
        .into_iter()
        .chain(fonts::load_preset_font_bytes(&default_cfg.mono_font))
        .chain(fonts::load_user_custom_font_bytes())
    {
        app_builder = app_builder.font(bytes);
    }

    match app_builder.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("penna UI error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn title(app: &PennaApp) -> String {
    if app.mode == AppMode::Welcome {
        app.tr().window_title_start.to_string()
    } else {
        format!("Penna — {}", app.tab().title())
    }
}

/// Maps the current `PennaApp` Light/Dark palette to an `iced::Theme`.
pub fn app_theme(app: &PennaApp) -> Theme {
    PennaTheme::for_mode(app.theme).iced_theme()
}

fn subscription(_app: &PennaApp) -> Subscription<Message> {
    let ticks = iced::time::every(Duration::from_millis(50)).map(|_| Message::Tick);
    let keys = keyboard::listen().filter_map(|event| match event {
        keyboard::Event::KeyPressed { key, modifiers, .. } => {
            Some(Message::KeyboardShortcut(key, modifiers))
        }
        _ => None,
    });
    let drops = iced::event::listen_with(|event, _status, _id| match event {
        iced::Event::Window(window::Event::FileDropped(path)) => Some(Message::FileDropped(path)),
        _ => None,
    });
    let open_evts = window::open_events().map(Message::WindowOpened);
    let close_reqs = window::close_requests().map(Message::WindowCloseRequested);
    let resizes = window::resize_events().map(|(_id, size)| Message::WindowResized(size));
    Subscription::batch([ticks, keys, drops, open_evts, close_reqs, resizes])
}

fn build_window_settings(cfg: &penna_fs::AppConfig) -> window::Settings {
    let mut settings = window::Settings {
        size: Size::new(cfg.window_width as f32, cfg.window_height as f32),
        position: window::Position::Centered,
        decorations: cfg.titlebar_style == TitlebarStyle::Native,
        icon: load_window_icon(),
        ..window::Settings::default()
    };
    #[cfg(target_os = "windows")]
    {
        settings.platform_specific = window::settings::PlatformSpecific {
            drag_and_drop: true,
            skip_taskbar: false,
            undecorated_shadow: true,
            corner_preference: window::settings::platform::CornerPreference::Round,
        };
    }
    settings
}

fn load_window_icon() -> Option<window::Icon> {
    let svg = include_bytes!("../../../assets/icons/penna.svg");
    let rasterizer = penna_render::SvgRasterizer::new();
    let img = penna_render::decode_image_bytes(svg, true, &rasterizer, 64, 1.0, false).ok()?;
    window::icon::from_rgba(img.pixels, img.width, img.height).ok()
}

/// Renders the root Penna UI element tree for the given application state.
pub fn view(app: &PennaApp) -> Element<'_, Message> {
    let theme = PennaTheme::for_mode(app.theme);
    let mut root = column![
        render_tab_bar(app, theme),
        rule::horizontal(1).style(subtle_rule_style(theme)),
        render_top_bar(app, theme),
        rule::horizontal(1).style(subtle_rule_style(theme)),
    ]
    .spacing(0);

    match app.top_bar {
        ActiveTopBar::Search { show_replace } => {
            root = root.push(render_search_bar(app, theme, show_replace));
            root = root.push(rule::horizontal(1).style(subtle_rule_style(theme)));
        }
        ActiveTopBar::None => {}
    }

    if app.tab().conflict_disk_content.is_some() {
        root = root.push(render_conflict_banner(app, theme));
        root = root.push(rule::horizontal(1).style(subtle_rule_style(theme)));
    }

    let main_body: Element<'_, Message> = match app.mode {
        AppMode::Welcome => render_welcome_body(app, theme),
        AppMode::Reader => render_reader_body(app, theme),
        AppMode::Split => render_split_body(app, theme),
        AppMode::Live => render_live_body(app, theme),
        AppMode::ImeSpike => render_ime_spike_body(app, theme),
    };

    let center_row: Element<'_, Message> = if app.show_sidebar {
        row![render_sidebar(app, theme), main_body]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        main_body
    };

    root = root
        .push(
            container(center_row)
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .push(rule::horizontal(1).style(subtle_rule_style(theme)))
        .push(render_status_bar(app, theme));

    let base = container(root)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(theme.bg_canvas.into()),
            ..Default::default()
        });

    let mut layers: Vec<Element<'_, Message>> = vec![base.into()];

    if app.config.titlebar_style == TitlebarStyle::Compact
        && app.popup == PopupOverlay::None
        && matches!(app.modal, ModalOverlay::None)
    {
        layers.push(render_compact_resize_handles());
    }

    match app.popup {
        PopupOverlay::None => {}
        PopupOverlay::HamburgerMenu => layers.push(render_hamburger_menu_popup(app, theme)),
        PopupOverlay::TabOverflowMenu => layers.push(render_tab_overflow_popup(app, theme)),
        PopupOverlay::WidthMenu => layers.push(render_width_menu_popup(app, theme)),
    }

    match &app.modal {
        ModalOverlay::None => {}
        ModalOverlay::QuickOpen { query } => {
            layers.push(render_quick_open_modal(app, theme, query));
        }
        ModalOverlay::Lightbox {
            title,
            handle,
            width,
            height,
        } => {
            layers.push(render_lightbox_modal(
                theme,
                app.active_fonts,
                app.tr().close_esc,
                title,
                handle,
                *width,
                *height,
            ));
        }
        ModalOverlay::Settings { section } => {
            layers.push(render_settings_modal(app, theme, *section));
        }
        ModalOverlay::UnsavedConfirm(pending) => {
            layers.push(render_unsaved_confirm_modal(app, theme, *pending));
        }
    }

    stack(layers).into()
}

fn render_compact_resize_handles<'a>() -> Element<'a, Message> {
    let edge_h = |dir: window::Direction| {
        mouse_area(
            container(space::horizontal())
                .width(Length::Fill)
                .height(Length::Fixed(4.0)),
        )
        .on_press(Message::WindowDragResize(dir))
    };
    let edge_v = |dir: window::Direction| {
        mouse_area(
            container(space::vertical())
                .width(Length::Fixed(4.0))
                .height(Length::Fill),
        )
        .on_press(Message::WindowDragResize(dir))
    };
    let corner = |dir: window::Direction| {
        mouse_area(
            container(space::horizontal())
                .width(Length::Fixed(6.0))
                .height(Length::Fixed(6.0)),
        )
        .on_press(Message::WindowDragResize(dir))
    };

    column![
        row![
            corner(window::Direction::NorthWest),
            edge_h(window::Direction::North),
            corner(window::Direction::NorthEast),
        ]
        .width(Length::Fill),
        row![
            edge_v(window::Direction::West),
            space::horizontal(),
            edge_v(window::Direction::East),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
        row![
            corner(window::Direction::SouthWest),
            edge_h(window::Direction::South),
            corner(window::Direction::SouthEast),
        ]
        .width(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn render_top_bar(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let t = app.tr();
    let mode_btn = |label: &'static str, mode: AppMode| {
        let active = app.mode == mode;
        button(text(label).size(12.5).font(if active {
            fonts.sans_semibold()
        } else {
            fonts.sans()
        }))
        .padding([4, 10])
        .style(ghost_button_style(theme, active))
        .on_press(Message::SwitchMode(mode))
    };

    let segmented_modes = container(
        row![
            mode_btn(t.top_reader, AppMode::Reader),
            mode_btn(t.top_split, AppMode::Split),
            mode_btn(t.top_live, AppMode::Live),
        ]
        .spacing(2),
    )
    .padding(2)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_code.into()),
        border: Border {
            color: theme.border_subtle,
            width: 1.0,
            radius: border::rounded(7.0).radius,
        },
        ..Default::default()
    });

    let header_title = if app.mode == AppMode::Welcome {
        t.start_title.to_string()
    } else {
        app.tab().title()
    };

    let drag_spacer: Element<'_, Message> = if app.config.titlebar_style == TitlebarStyle::Compact {
        mouse_area(
            container(space::horizontal())
                .width(Length::Fill)
                .height(Length::Fixed(24.0)),
        )
        .on_press(Message::WindowDragStart)
        .on_double_click(Message::WindowToggleMaximize)
        .into()
    } else {
        space::horizontal().into()
    };

    let mut top_row = row![
        button(text(t.top_files).size(12.5).font(fonts.sans()))
            .padding([4, 9])
            .style(ghost_button_style(theme, app.show_sidebar))
            .on_press(Message::ToggleSidebar),
        text(header_title)
            .size(13.5)
            .font(fonts.sans_semibold())
            .color(theme.text_primary),
        drag_spacer,
        segmented_modes,
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if app.show_ime_spike_button {
        top_row = top_row.push(
            button(text("IME").size(12).font(fonts.sans()))
                .padding([4, 8])
                .style(ghost_button_style(theme, app.mode == AppMode::ImeSpike))
                .on_press(Message::SwitchMode(AppMode::ImeSpike)),
        );
    }

    top_row = top_row
        .push(
            button(text(t.top_toc).size(12.5).font(fonts.sans()))
                .padding([4, 9])
                .style(ghost_button_style(theme, app.show_toc))
                .on_press(Message::ToggleToc),
        )
        .push(
            button(text(t.top_settings).size(12.5).font(fonts.sans()))
                .padding([4, 9])
                .style(ghost_button_style(
                    theme,
                    matches!(app.modal, ModalOverlay::Settings { .. }),
                ))
                .on_press(Message::OpenSettings),
        );

    container(top_row)
        .width(Length::Fill)
        .padding([6, 14])
        .style(move |_| iced::widget::container::Style {
            background: Some(theme.bg_surface.into()),
            ..Default::default()
        })
        .into()
}

fn render_conflict_banner(app: &PennaApp, theme: PennaTheme) -> Element<'static, Message> {
    let fonts = app.active_fonts;
    let t = app.tr();
    let warn = theme.alert_style(penna_core::AlertKind::Warning);
    container(
        row![
            text(t.conflict_banner_text)
                .size(13)
                .font(fonts.sans_bold())
                .color(warn.title),
            space::horizontal(),
            button(text(t.conflict_reload).size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::ReloadFromDisk),
            button(text(t.conflict_keep).size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::KeepLocalEdits),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([8, 14])
    .style(move |_| iced::widget::container::Style {
        background: Some(warn.tint.into()),
        ..Default::default()
    })
    .into()
}

fn render_reader_body(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let doc_view = render_document(app, theme);
    if app.show_toc && !app.tab().doc.toc.is_empty() {
        row![
            doc_view,
            render_toc_panel(
                &app.tab().doc.toc,
                app.tr().outline_header,
                theme,
                app.active_fonts,
            )
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        doc_view
    }
}

fn render_live_body(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let doc_view = render_live_document(app, theme);
    if app.show_toc && !app.tab().doc.toc.is_empty() {
        row![
            doc_view,
            render_toc_panel(
                &app.tab().doc.toc,
                app.tr().outline_header,
                theme,
                app.active_fonts,
            )
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        doc_view
    }
}

fn render_split_body(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let t = app.tr();
    let toolbar = row![
        snippet_btn("H2", SlashCommand::H2, theme, fonts),
        snippet_btn(t.snippet_todo, SlashCommand::Todo, theme, fonts),
        snippet_btn(t.snippet_alert, SlashCommand::Alert, theme, fonts),
        snippet_btn(t.snippet_code, SlashCommand::Code, theme, fonts),
        snippet_btn(t.snippet_math, SlashCommand::Math, theme, fonts),
        snippet_btn("Mermaid", SlashCommand::Mermaid, theme, fonts),
        snippet_btn(t.snippet_table, SlashCommand::Table, theme, fonts),
        snippet_btn(t.snippet_carousel, SlashCommand::Carousel, theme, fonts),
    ]
    .spacing(6);

    let editor = text_editor(&app.tab().editor_content)
        .on_action(Message::EditorAction)
        .font(fonts.mono())
        .size(14)
        .height(Length::Fill);

    let left_pane = container(column![
        container(toolbar).padding(8),
        rule::horizontal(1).style(subtle_rule_style(theme)),
        editor,
    ])
    .width(Length::FillPortion(1))
    .height(Length::Fill)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_surface.into()),
        ..Default::default()
    });

    let right_pane = container(render_document(app, theme))
        .width(Length::FillPortion(1))
        .height(Length::Fill);

    row![
        left_pane,
        rule::vertical(1).style(subtle_rule_style(theme)),
        right_pane,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn snippet_btn(
    label: &'static str,
    cmd: SlashCommand,
    theme: PennaTheme,
    fonts: fonts::ActiveFonts,
) -> Element<'static, Message> {
    button(text(label).size(12).font(fonts.sans()))
        .padding([3, 8])
        .style(outline_button_style(theme))
        .on_press(Message::InsertSnippet(cmd))
        .into()
}

fn render_ime_spike_body(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let byte_len = app.ime_spike_text.len();
    let char_len = app.ime_spike_text.chars().count();
    let slash_ready = app.slash_guard_ready();

    let panel = column![
        text("Phase 0 Spike A: Windows DirectWrite + Korean 2-Beolsik IME (Iced / cosmic-text)")
            .size(20)
            .font(fonts.sans_bold())
            .color(theme.text_primary),
        text("Type Korean 2-beolsik syllables (e.g. ㄱ -> 가 -> 각 -> 가나다) in both inputs below to verify preedit composition, caret placement, and backspace.")
            .size(14)
            .font(fonts.sans())
            .color(theme.text_secondary),
        container(
            column![
                text("DirectWrite Font Fallback Check:")
                    .size(13)
                    .font(fonts.sans_bold())
                    .color(theme.text_secondary),
                text("Sans: 다람쥐 헌 쳇바퀴에 타고파 — Penna Native Markdown 0123456789")
                    .size(16)
                    .font(fonts.sans())
                    .color(theme.text_primary),
                text("Mono: fn toggle_checkbox(span: Range<usize>) -> bool { /* 한글 주석 */ true }")
                    .size(14)
                    .font(fonts.mono())
                    .color(theme.accent_primary),
            ]
            .spacing(6),
        )
        .padding(12)
        .width(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(theme.bg_surface.into()),
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: border::rounded(6.0).radius,
            },
            ..Default::default()
        }),
        text("Single-Line IME Test Input:")
            .size(13)
            .font(fonts.sans_bold())
            .color(theme.text_secondary),
        text_input("Type Hangul here...", &app.ime_spike_text)
            .on_input(Message::ImeSpikeInputChanged)
            .padding(10)
            .size(16),
        text(format!(
            "UTF-8 bytes: {byte_len} | chars: {char_len} | slash_guard_ready: {slash_ready} | content: {}",
            app.ime_spike_text
        ))
        .size(13)
        .font(fonts.mono())
        .color(theme.accent_primary),
        text("Multi-Line Editor IME Test (Split Buffer):")
            .size(13)
            .font(fonts.sans_bold())
            .color(theme.text_secondary),
        text_editor(&app.tab().editor_content)
            .on_action(Message::EditorAction)
            .font(fonts.sans())
            .size(15)
            .height(Length::Fixed(240.0)),
    ]
    .spacing(12)
    .width(Length::Fixed(780.0));

    container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .padding(24)
        .into()
}

fn render_status_bar(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let t = app.tr();
    let tab = app.tab();
    let cursor = tab.editor_content.cursor().position;
    let words = tab.buffer.word_count();
    let dirty_state = if tab.buffer.is_dirty() {
        t.status_modified
    } else {
        t.status_clean
    };
    let theme_name = match app.theme {
        penna_render::ThemeMode::Light => t.theme_light,
        penna_render::ThemeMode::Dark => t.theme_dark,
    };
    let width_label = app.locale.width_badge(app.config.readable_width);
    let toast = app.status_toast.as_deref().unwrap_or("");

    container(
        row![
            button(text("☰").size(13).font(fonts.sans_semibold()))
                .padding([2, 7])
                .style(status_bar_button_style(
                    theme,
                    app.popup == PopupOverlay::HamburgerMenu,
                ))
                .on_press(Message::ToggleHamburgerMenu),
            text(app.locale.ln_col(cursor.line + 1, cursor.column + 1))
                .size(12)
                .font(fonts.mono())
                .color(theme.text_secondary),
            text("UTF-8")
                .size(12)
                .font(fonts.sans())
                .color(theme.text_muted),
            text(app.locale.words_count(words))
                .size(12)
                .font(fonts.sans())
                .color(theme.text_secondary),
            text(dirty_state)
                .size(12)
                .font(fonts.sans())
                .color(theme.accent_primary),
            space::horizontal(),
            text(toast)
                .size(12)
                .font(fonts.sans())
                .color(theme.accent_primary),
            button(text(width_label).size(12).font(fonts.sans()))
                .padding([2, 7])
                .style(status_bar_button_style(
                    theme,
                    app.popup == PopupOverlay::WidthMenu,
                ))
                .on_press(Message::ToggleWidthMenu),
            button(text(theme_name).size(12).font(fonts.sans()))
                .padding([2, 7])
                .style(status_bar_button_style(theme, false))
                .on_press(Message::ToggleTheme),
            text("|")
                .size(11.5)
                .font(fonts.sans())
                .color(theme.border_subtle),
            text(format!("Penna v{}", env!("CARGO_PKG_VERSION")))
                .size(12)
                .font(fonts.sans())
                .color(theme.text_muted),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([4, 12])
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_surface.into()),
        ..Default::default()
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::bootstrap_summary;

    #[test]
    fn bootstrap_summary_lists_domain_crates() {
        let summary = bootstrap_summary();
        assert!(summary.contains("penna-core"));
        assert!(summary.contains("penna-editor"));
        assert!(summary.contains("penna-render"));
        assert!(summary.contains("penna-fs"));
        assert!(summary.contains("iced"));
    }
}

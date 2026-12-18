use iced::border;
use iced::widget::{button, checkbox, rule, scrollable};
use iced::{Background, Border, Color, Theme};
use penna_core::AlertKind;
use penna_fs::TabScrollbarMode;
use penna_render::ThemeMode;

/// Styling tokens for a GitHub Alert card (`PRD-03` Section 4.2).
#[derive(Debug, Clone, Copy)]
pub(crate) struct AlertStyle {
    /// Left `3.5px` accent border color.
    pub border: Color,
    /// Alert badge title color.
    pub title: Color,
    /// Subtle card background tint.
    pub tint: Color,
    /// Display header label.
    pub label: &'static str,
}

/// Complete `PRD-03` Light/Dark design token palette for `penna-app`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PennaTheme {
    /// Active theme variant.
    pub mode: ThemeMode,
    /// Main document/preview background (`#FFFFFF` / `#111317`).
    pub bg_canvas: Color,
    /// Sidebar, tabbar, toolbar background (`#F6F8FA` / `#181B21`).
    pub bg_surface: Color,
    /// Popovers, menus, active segment pill (`#FFFFFF` / `#1F242C`).
    pub bg_elevated: Color,
    /// Code block background (`#F3F5F8` / `#161A22`).
    pub bg_code: Color,
    /// Inline code pill fill (`#EEF1F5` / `#232834`).
    pub bg_code_pill: Color,
    /// Inline code pill text (`#24292F` / `#D0D7DE`).
    pub fg_code_pill: Color,
    /// Subtle hover background (`#EAECEF` / `#242934`).
    pub bg_hover: Color,
    /// Table alternating row stripe (`#FAFBFC` / `#151820`).
    pub bg_table_stripe: Color,
    /// Subtle dividers, table borders, card edges (`#E5E7EB` / `#2A303C`).
    pub border_subtle: Color,
    /// Active input focus border (`#2563EB` / `#3B82F6`).
    #[expect(dead_code)]
    pub border_focus: Color,
    /// Primary prose & heading color (`#1F2328` / `#E6EDF3`).
    pub text_primary: Color,
    /// Blockquotes, metadata, captions (`#57606A` / `#9CA3AF`).
    pub text_secondary: Color,
    /// Line numbers, muted placeholders (`#8B949E` / `#6B7280`).
    pub text_muted: Color,
    /// Links, active indicators (`#2563EB` / `#60A5FA`).
    pub accent_primary: Color,
    /// Selection highlight (`rgba(37,99,235,0.16)` / `rgba(96,165,250,0.24)`).
    #[expect(dead_code)]
    pub selection_bg: Color,
}

const fn color_rgb(hex: u32) -> Color {
    let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let b = (hex & 0xFF) as f32 / 255.0;
    Color::from_rgb(r, g, b)
}

const fn color_rgba(hex: u32, alpha: f32) -> Color {
    let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let b = (hex & 0xFF) as f32 / 255.0;
    Color::from_rgba(r, g, b, alpha)
}

impl PennaTheme {
    /// Constructs the token palette for `mode`.
    pub(crate) const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                mode,
                bg_canvas: color_rgb(0xFF_FFFF),
                bg_surface: color_rgb(0xF6_F8FA),
                bg_elevated: color_rgb(0xFF_FFFF),
                bg_code: color_rgb(0xF3_F5F8),
                bg_code_pill: color_rgb(0xEE_F1F5),
                fg_code_pill: color_rgb(0x24_292F),
                bg_hover: color_rgb(0xEA_ECEF),
                bg_table_stripe: color_rgb(0xFA_FBFC),
                border_subtle: color_rgb(0xE5_E7EB),
                border_focus: color_rgb(0x25_63EB),
                text_primary: color_rgb(0x1F_2328),
                text_secondary: color_rgb(0x57_606A),
                text_muted: color_rgb(0x8B_949E),
                accent_primary: color_rgb(0x25_63EB),
                selection_bg: color_rgba(0x25_63EB, 0.16),
            },
            ThemeMode::Dark => Self {
                mode,
                bg_canvas: color_rgb(0x0B_0D10),
                bg_surface: color_rgb(0x14_161A),
                bg_elevated: color_rgb(0x1C_2026),
                bg_code: color_rgb(0x11_1318),
                bg_code_pill: color_rgb(0x18_1C24),
                fg_code_pill: color_rgb(0x93_B4E8),
                bg_hover: color_rgb(0x1E_222B),
                bg_table_stripe: color_rgb(0x0B_0D10),
                border_subtle: color_rgb(0x20_242C),
                border_focus: color_rgb(0x3B_82F6),
                text_primary: color_rgb(0xE6_EDF3),
                text_secondary: color_rgb(0x9C_A3AF),
                text_muted: color_rgb(0x6B_7280),
                accent_primary: color_rgb(0x60_A5FA),
                selection_bg: color_rgba(0x60_A5FA, 0.24),
            },
        }
    }

    /// Subtle tint for emphasized/italic prose (`#4B5563` / `#B8C7DF`).
    pub(crate) const fn text_emphasis(&self) -> Color {
        match self.mode {
            ThemeMode::Light => color_rgb(0x4B_5563),
            ThemeMode::Dark => color_rgb(0xB8_C7DF),
        }
    }

    /// Maps Penna theme mode to `iced::Theme`.
    pub(crate) const fn iced_theme(&self) -> Theme {
        match self.mode {
            ThemeMode::Light => Theme::Light,
            ThemeMode::Dark => Theme::Dark,
        }
    }

    /// Returns the `PRD-03` Alert colors for `kind` with Antigravity-grade subtle surface tints.
    pub(crate) const fn alert_style(&self, kind: AlertKind) -> AlertStyle {
        match (self.mode, kind) {
            (ThemeMode::Light, AlertKind::Note) => AlertStyle {
                border: color_rgb(0x09_69DA),
                title: color_rgb(0x09_69DA),
                tint: color_rgb(0xF0_F6FF),
                label: "NOTE",
            },
            (ThemeMode::Dark, AlertKind::Note) => AlertStyle {
                border: color_rgb(0x2F_81F7),
                title: color_rgb(0x58_A6FF),
                tint: Color::TRANSPARENT,
                label: "NOTE",
            },
            (ThemeMode::Light, AlertKind::Tip) => AlertStyle {
                border: color_rgb(0x1A_7F37),
                title: color_rgb(0x1A_7F37),
                tint: color_rgb(0xF0_FDF4),
                label: "TIP",
            },
            (ThemeMode::Dark, AlertKind::Tip) => AlertStyle {
                border: color_rgb(0x2E_A043),
                title: color_rgb(0x3F_B950),
                tint: Color::TRANSPARENT,
                label: "TIP",
            },
            (ThemeMode::Light, AlertKind::Important) => AlertStyle {
                border: color_rgb(0x82_50DF),
                title: color_rgb(0x82_50DF),
                tint: color_rgb(0xFA_F5FF),
                label: "IMPORTANT",
            },
            (ThemeMode::Dark, AlertKind::Important) => AlertStyle {
                border: color_rgb(0x89_57E5),
                title: color_rgb(0xA3_71F7),
                tint: Color::TRANSPARENT,
                label: "IMPORTANT",
            },
            (ThemeMode::Light, AlertKind::Warning) => AlertStyle {
                border: color_rgb(0x9A_6700),
                title: color_rgb(0x9A_6700),
                tint: color_rgb(0xFF_FBEB),
                label: "WARNING",
            },
            (ThemeMode::Dark, AlertKind::Warning) => AlertStyle {
                border: color_rgb(0xD2_9922),
                title: color_rgb(0xD2_9922),
                tint: Color::TRANSPARENT,
                label: "WARNING",
            },
            (ThemeMode::Light, AlertKind::Caution) => AlertStyle {
                border: color_rgb(0xCF_222E),
                title: color_rgb(0xCF_222E),
                tint: color_rgb(0xFE_F2F2),
                label: "CAUTION",
            },
            (ThemeMode::Dark, AlertKind::Caution) => AlertStyle {
                border: color_rgb(0xF8_5149),
                title: color_rgb(0xF8_5149),
                tint: Color::TRANSPARENT,
                label: "CAUTION",
            },
        }
    }
}

/// Calm Chrome ghost button style for segmented mode tabs, toolbar toggles, and TOC items.
pub(crate) fn ghost_button_style(
    theme: PennaTheme,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_iced_theme, status| {
        let (background, border, text_color) = match (active, status) {
            (true, _) => (
                Some(Background::Color(theme.bg_elevated)),
                Border {
                    color: theme.border_subtle,
                    width: 1.0,
                    radius: border::rounded(6.0).radius,
                },
                theme.text_primary,
            ),
            (false, button::Status::Hovered | button::Status::Pressed) => (
                Some(Background::Color(theme.bg_hover)),
                Border::default().rounded(6.0),
                theme.text_primary,
            ),
            (false, _) => (None, Border::default().rounded(6.0), theme.text_secondary),
        };
        button::Style {
            background,
            text_color,
            border,
            ..button::Style::default()
        }
    }
}

/// Compact titlebar close (`×`) button with Windows 11 red hover highlight.
pub(crate) fn close_window_button_style(
    theme: PennaTheme,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_iced_theme, status| {
        let (background, text_color) = match status {
            button::Status::Hovered | button::Status::Pressed => (
                Some(Background::Color(Color::from_rgb8(0xE8, 0x11, 0x23))),
                Color::WHITE,
            ),
            _ => (None, theme.text_secondary),
        };
        button::Style {
            background,
            text_color,
            border: Border::default().rounded(4.0),
            ..button::Style::default()
        }
    }
}

/// Compact status-bar clickable button style (`☰`, `Width`, `Dark`/`Light`).
pub(crate) fn status_bar_button_style(
    theme: PennaTheme,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_iced_theme, status| {
        let (background, text_color) = match (active, status) {
            (true, _) => (
                Some(Background::Color(theme.bg_elevated)),
                theme.text_primary,
            ),
            (false, button::Status::Hovered | button::Status::Pressed) => {
                (Some(Background::Color(theme.bg_hover)), theme.text_primary)
            }
            (false, _) => (None, theme.text_secondary),
        };
        button::Style {
            background,
            text_color,
            border: Border::default().rounded(4.0),
            ..button::Style::default()
        }
    }
}

/// Quiet bordered button style for `Save`, `Copy`, Carousel `<` / `>`, and Split snippets.
pub(crate) fn outline_button_style(
    theme: PennaTheme,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_iced_theme, status| {
        let (bg, text_color) = match status {
            button::Status::Hovered | button::Status::Pressed => {
                (theme.bg_hover, theme.text_primary)
            }
            _ => (theme.bg_surface, theme.text_secondary),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: border::rounded(6.0).radius,
            },
            ..button::Style::default()
        }
    }
}

/// Capsule pill button style for Antigravity Carousel (`Previous` / `Next`).
pub(crate) fn pill_button_style(
    theme: PennaTheme,
    enabled: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_iced_theme, status| {
        let (bg, border_color, text_color) = if !enabled {
            (
                Some(Background::Color(theme.bg_surface)),
                theme.border_subtle,
                theme.text_muted,
            )
        } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            (
                Some(Background::Color(theme.bg_hover)),
                theme.border_subtle,
                theme.text_primary,
            )
        } else {
            (
                Some(Background::Color(theme.bg_elevated)),
                theme.border_subtle,
                theme.text_primary,
            )
        };
        button::Style {
            background: bg,
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: border::rounded(14.0).radius,
            },
            ..button::Style::default()
        }
    }
}

/// Subtle divider rule style matching `theme.border_subtle`.
pub(crate) fn subtle_rule_style(theme: PennaTheme) -> impl Fn(&Theme) -> rule::Style {
    move |_iced_theme| rule::Style {
        color: theme.border_subtle,
        radius: border::rounded(0.0).radius,
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

/// Circular checkbox style for Reader Mode interactive task lists (`DESIGN-01`).
pub(crate) fn checkbox_style(
    theme: PennaTheme,
) -> impl Fn(&Theme, checkbox::Status) -> checkbox::Style {
    move |_iced_theme, status| {
        let is_checked = matches!(
            status,
            checkbox::Status::Active { is_checked: true }
                | checkbox::Status::Hovered { is_checked: true }
                | checkbox::Status::Disabled { is_checked: true }
        );
        let is_hovered = matches!(status, checkbox::Status::Hovered { .. });

        let (background, border_color) = if is_checked {
            (theme.bg_canvas, theme.accent_primary)
        } else if is_hovered {
            (theme.bg_hover, theme.accent_primary)
        } else {
            (theme.bg_canvas, theme.accent_primary)
        };

        checkbox::Style {
            background: Background::Color(background),
            icon_color: theme.accent_primary,
            border: Border {
                color: border_color,
                width: 1.5,
                radius: border::rounded(8.0).radius,
            },
            text_color: Some(theme.text_primary),
        }
    }
}

/// Slim 5px scrollbar for main document, sidebar, outline, and modal lists.
pub(crate) fn thin_scrollbar() -> scrollable::Scrollbar {
    scrollable::Scrollbar::new()
        .width(5)
        .scroller_width(5)
        .margin(2)
}

/// Ultra-slim 4px horizontal scrollbar for fenced code blocks (non-overlapping).
pub(crate) fn thin_code_scrollbar() -> scrollable::Scrollbar {
    scrollable::Scrollbar::new()
        .width(4)
        .scroller_width(4)
        .spacing(2)
}

/// Top tab bar scrollbar supporting Option A (`Thin`) and Option B (`Hidden`).
pub(crate) fn tab_bar_scrollbar(mode: TabScrollbarMode) -> scrollable::Scrollbar {
    match mode {
        TabScrollbarMode::Thin => scrollable::Scrollbar::new()
            .width(3)
            .scroller_width(3)
            .spacing(2),
        TabScrollbarMode::Hidden => scrollable::Scrollbar::hidden(),
    }
}

/// Sleek minimal scrollbar style matching Antigravity's calm UI with hover-aware alpha fade.
pub(crate) fn subtle_scrollable_style(
    theme: PennaTheme,
) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |iced_theme, status| {
        let mut style = scrollable::default(iced_theme, status);
        let (v_color, h_color) = match status {
            scrollable::Status::Dragged {
                is_horizontal_scrollbar_dragged,
                is_vertical_scrollbar_dragged,
                is_horizontal_scrollbar_disabled,
                is_vertical_scrollbar_disabled,
            } => (
                scrollbar_axis_color(
                    theme,
                    is_vertical_scrollbar_disabled,
                    is_vertical_scrollbar_dragged,
                    false,
                ),
                scrollbar_axis_color(
                    theme,
                    is_horizontal_scrollbar_disabled,
                    is_horizontal_scrollbar_dragged,
                    false,
                ),
            ),
            scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered,
                is_vertical_scrollbar_hovered,
                is_horizontal_scrollbar_disabled,
                is_vertical_scrollbar_disabled,
            } => (
                scrollbar_axis_color(
                    theme,
                    is_vertical_scrollbar_disabled,
                    false,
                    is_vertical_scrollbar_hovered,
                ),
                scrollbar_axis_color(
                    theme,
                    is_horizontal_scrollbar_disabled,
                    false,
                    is_horizontal_scrollbar_hovered,
                ),
            ),
            scrollable::Status::Active {
                is_horizontal_scrollbar_disabled,
                is_vertical_scrollbar_disabled,
            } => (
                if is_vertical_scrollbar_disabled {
                    Color::TRANSPARENT
                } else {
                    Color {
                        a: 0.16,
                        ..theme.text_muted
                    }
                },
                if is_horizontal_scrollbar_disabled {
                    Color::TRANSPARENT
                } else {
                    Color {
                        a: 0.16,
                        ..theme.text_muted
                    }
                },
            ),
        };
        style.vertical_rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                background: Background::Color(v_color),
                border: border::rounded(3.0),
            },
        };
        style.horizontal_rail = scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                background: Background::Color(h_color),
                border: border::rounded(3.0),
            },
        };
        style
    }
}

fn scrollbar_axis_color(
    theme: PennaTheme,
    disabled: bool,
    dragged: bool,
    bar_hovered: bool,
) -> Color {
    if disabled {
        Color::TRANSPARENT
    } else if dragged {
        Color {
            a: 0.85,
            ..theme.text_secondary
        }
    } else if bar_hovered {
        Color {
            a: 0.62,
            ..theme.text_muted
        }
    } else {
        Color {
            a: 0.28,
            ..theme.text_muted
        }
    }
}

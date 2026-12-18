use iced::border;
use iced::widget::image::Handle;
use iced::widget::{
    Id, button, column, container, image, mouse_area, row, rule, scrollable, space, text,
    text_input,
};
use iced::{Alignment, Border, Color, Element, Length, Padding};
use penna_fs::{ReadableWidth, TabScrollbarMode, ThemeSetting, TitlebarStyle, fuzzy_score};

use crate::fonts::{ActiveFonts, MONO_PRESETS, PROSE_PRESETS};
use crate::state::{Message, PendingClose, PennaApp, PopupOverlay, SettingsSection};
use crate::theme::{
    PennaTheme, close_window_button_style, ghost_button_style, outline_button_style,
    subtle_rule_style, subtle_scrollable_style, tab_bar_scrollbar, thin_scrollbar,
};

/// Stable widget ID for the top horizontal tab strip scrollable.
pub(crate) fn tab_bar_scroll_id() -> Id {
    Id::new("penna-tab-bar-scroll")
}

fn render_tab_item(
    idx: usize,
    title: String,
    active: bool,
    theme: PennaTheme,
    fonts: ActiveFonts,
) -> Element<'static, Message> {
    let label = text(title)
        .size(12)
        .font(if active {
            fonts.sans_semibold()
        } else {
            fonts.sans()
        })
        .color(if active {
            theme.text_primary
        } else {
            theme.text_secondary
        });

    let open_btn = button(label)
        .padding([3, 8])
        .style(ghost_button_style(theme, active))
        .on_press(Message::SelectTab(idx));

    let close_btn = button(text("×").size(12).font(fonts.sans()))
        .padding([3, 6])
        .style(ghost_button_style(theme, false))
        .on_press(Message::CloseTab(idx));

    let tab_pill = container(
        row![open_btn, close_btn]
            .spacing(1)
            .align_y(Alignment::Center),
    )
    .padding(1)
    .style(move |_| iced::widget::container::Style {
        background: Some(
            if active {
                theme.bg_elevated
            } else {
                theme.bg_surface
            }
            .into(),
        ),
        border: Border {
            color: if active {
                theme.border_subtle
            } else {
                Color::TRANSPARENT
            },
            width: 1.0,
            radius: border::rounded(6.0).radius,
        },
        ..Default::default()
    });

    mouse_area(tab_pill)
        .on_middle_press(Message::CloseTab(idx))
        .into()
}

/// Renders the VS Code / Zed style multi-tab strip (integrated Compact titlebar when enabled).
pub(crate) fn render_tab_bar(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let is_compact = app.config.titlebar_style == TitlebarStyle::Compact;
    let mut tabs_row = row![].spacing(4).align_y(Alignment::Center);

    for (idx, tab) in app.tabs.iter().enumerate() {
        tabs_row = tabs_row.push(render_tab_item(
            idx,
            tab.title(),
            idx == app.active_tab,
            theme,
            fonts,
        ));
    }

    let tabs_scroll = mouse_area(
        scrollable(tabs_row)
            .id(tab_bar_scroll_id())
            .direction(scrollable::Direction::Horizontal(tab_bar_scrollbar(
                app.config.tab_scrollbar,
            )))
            .style(subtle_scrollable_style(theme))
            .on_scroll(Message::TabBarScrolled)
            .width(Length::Fill),
    )
    .on_scroll(Message::TabBarWheelScrolled);

    let mut bar_row = row![].spacing(6).align_y(Alignment::Center);

    if is_compact {
        let brand = container(
            text("Penna")
                .size(12)
                .font(fonts.sans_bold())
                .color(theme.accent_primary),
        )
        .padding([3, 8]);
        bar_row = bar_row.push(
            mouse_area(brand)
                .on_press(Message::WindowDragStart)
                .on_double_click(Message::WindowToggleMaximize),
        );
    }

    bar_row = bar_row.push(container(tabs_scroll).width(Length::Fill));

    if app.is_tab_bar_overflowing() {
        bar_row = bar_row.push(
            button(text("...").size(12).font(fonts.sans_semibold()))
                .padding([3, 8])
                .style(ghost_button_style(
                    theme,
                    app.popup == PopupOverlay::TabOverflowMenu,
                ))
                .on_press(Message::ToggleTabOverflowMenu),
        );
    }

    bar_row = bar_row.push(
        button(text("+").size(13).font(fonts.sans_semibold()))
            .padding([3, 8])
            .style(ghost_button_style(theme, false))
            .on_press(Message::NewTab),
    );

    if is_compact {
        let drag_gap = container(space::horizontal())
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(24.0));
        bar_row = bar_row
            .push(
                mouse_area(drag_gap)
                    .on_press(Message::WindowDragStart)
                    .on_double_click(Message::WindowToggleMaximize),
            )
            .push(
                button(text("─").size(11.5).font(fonts.sans()))
                    .padding([4, 10])
                    .style(ghost_button_style(theme, false))
                    .on_press(Message::WindowMinimize),
            )
            .push(
                button(text("□").size(11.5).font(fonts.sans()))
                    .padding([4, 10])
                    .style(ghost_button_style(theme, false))
                    .on_press(Message::WindowToggleMaximize),
            )
            .push(
                button(text("×").size(13).font(fonts.sans()))
                    .padding([3, 10])
                    .style(close_window_button_style(theme))
                    .on_press(Message::RequestAppClose),
            );
    }

    container(bar_row)
        .width(Length::Fill)
        .padding([4, 10])
        .style(move |_| iced::widget::container::Style {
            background: Some(theme.bg_canvas.into()),
            ..Default::default()
        })
        .into()
}

/// Renders the collapsible Workspace Markdown file tree sidebar (`PRD-02` `F-03.3`).
pub(crate) fn render_sidebar(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let root_name = app
        .workspace_root
        .as_ref()
        .and_then(|p| p.file_name())
        .map_or_else(
            || "NO WORKSPACE".to_string(),
            |n| n.to_string_lossy().to_uppercase(),
        );

    let header_actions = row![
        button(text("Folder").size(11).font(fonts.sans_semibold()))
            .padding([2, 7])
            .style(outline_button_style(theme))
            .on_press(Message::OpenFolderDialog),
        button(text("↻").size(12).font(fonts.sans_semibold()))
            .padding([2, 7])
            .style(ghost_button_style(theme, false))
            .on_press(Message::RefreshWorkspace),
        button(text("Home").size(11).font(fonts.sans()))
            .padding([2, 7])
            .style(ghost_button_style(
                theme,
                app.mode == crate::state::AppMode::Welcome
            ))
            .on_press(Message::ShowWelcome),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    let mut rows: Vec<Element<'_, Message>> = vec![
        text(root_name)
            .size(11)
            .font(fonts.sans_bold())
            .color(theme.text_muted)
            .into(),
        header_actions.into(),
    ];

    if let Some(root) = &app.workspace_root {
        rows.push(
            text(truncate_path_label(root, 32))
                .size(10.5)
                .font(fonts.mono())
                .color(theme.text_muted)
                .into(),
        );
    }
    rows.push(rule::horizontal(1).style(subtle_rule_style(theme)).into());

    if app.workspace_root.is_none() {
        push_sidebar_no_workspace(app, theme, &mut rows);
    } else if app.workspace_files.is_empty() {
        push_sidebar_empty_workspace(theme, fonts, &mut rows);
    } else {
        push_sidebar_entries(app, theme, &mut rows);
    }

    container(
        scrollable(column(rows).spacing(2))
            .direction(scrollable::Direction::Vertical(thin_scrollbar()))
            .style(subtle_scrollable_style(theme))
            .height(Length::Fill),
    )
    .width(Length::Fixed(244.0))
    .height(Length::Fill)
    .padding(12)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_surface.into()),
        border: Border {
            color: theme.border_subtle,
            width: 1.0,
            radius: border::rounded(0.0).radius,
        },
        ..Default::default()
    })
    .into()
}

fn push_sidebar_no_workspace<'a>(
    app: &'a PennaApp,
    theme: PennaTheme,
    rows: &mut Vec<Element<'a, Message>>,
) {
    let fonts = app.active_fonts;
    rows.push(
        text("Open a folder to browse Markdown files.")
            .size(12)
            .font(fonts.sans())
            .color(theme.text_secondary)
            .into(),
    );
    rows.push(
        button(text("Open Folder...").size(12).font(fonts.sans_semibold()))
            .padding([5, 10])
            .style(outline_button_style(theme))
            .on_press(Message::OpenFolderDialog)
            .into(),
    );
    if app.config.recent_workspaces.is_empty() {
        return;
    }
    rows.push(
        container(
            text("RECENT WORKSPACES")
                .size(10.5)
                .font(fonts.sans_bold())
                .color(theme.text_muted),
        )
        .padding(Padding {
            top: 8.0,
            right: 0.0,
            bottom: 2.0,
            left: 0.0,
        })
        .into(),
    );
    for ws in app.config.recent_workspaces.iter().take(5) {
        let label = ws.file_name().map_or_else(
            || ws.to_string_lossy().into_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        rows.push(
            button(text(label).size(12).font(fonts.sans()))
                .width(Length::Fill)
                .padding([3, 6])
                .style(ghost_button_style(theme, false))
                .on_press(Message::OpenWorkspaceFolder(ws.clone()))
                .into(),
        );
    }
}

fn push_sidebar_empty_workspace(
    theme: PennaTheme,
    fonts: ActiveFonts,
    rows: &mut Vec<Element<'_, Message>>,
) {
    rows.push(
        text("No .md files in this folder.")
            .size(12)
            .font(fonts.sans())
            .color(theme.text_secondary)
            .into(),
    );
    rows.push(
        button(text("New Note").size(12).font(fonts.sans_semibold()))
            .padding([5, 10])
            .style(outline_button_style(theme))
            .on_press(Message::NewTab)
            .into(),
    );
}

fn push_sidebar_entries<'a>(
    app: &'a PennaApp,
    theme: PennaTheme,
    rows: &mut Vec<Element<'a, Message>>,
) {
    let fonts = app.active_fonts;
    let active_path = app.tab().file_path.as_deref();
    for entry in &app.workspace_files {
        if entry
            .path
            .ancestors()
            .skip(1)
            .any(|ancestor| app.collapsed_dirs.contains(ancestor))
        {
            continue;
        }
        let indent = (entry.depth as f32) * 12.0;
        let name = entry
            .path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        if entry.is_dir {
            let collapsed = app.collapsed_dirs.contains(&entry.path);
            let marker = if collapsed { "▸" } else { "▾" };
            rows.push(
                button(
                    container(
                        text(format!("{marker} {name}"))
                            .size(12.5)
                            .font(fonts.sans_semibold())
                            .color(theme.text_secondary),
                    )
                    .padding(Padding {
                        top: 2.0,
                        right: 4.0,
                        bottom: 2.0,
                        left: indent,
                    }),
                )
                .width(Length::Fill)
                .padding([2, 6])
                .style(ghost_button_style(theme, false))
                .on_press(Message::ToggleWorkspaceDir(entry.path.clone()))
                .into(),
            );
        } else {
            let is_active = active_path == Some(entry.path.as_path());
            rows.push(
                button(
                    container(text(name).size(12.5).font(if is_active {
                        fonts.sans_semibold()
                    } else {
                        fonts.sans()
                    }))
                    .padding(Padding {
                        top: 2.0,
                        right: 4.0,
                        bottom: 2.0,
                        left: indent,
                    }),
                )
                .width(Length::Fill)
                .padding([2, 6])
                .style(ghost_button_style(theme, is_active))
                .on_press(Message::OpenWorkspaceFile(entry.path.clone()))
                .into(),
            );
        }
    }
}

/// Renders the Start / Welcome screen shown when Penna launches without an open document.
pub(crate) fn render_welcome_body(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;

    let action_card = |title: &'static str, shortcut: &'static str, msg: Message| {
        button(
            column![
                text(title)
                    .size(14.5)
                    .font(fonts.sans_semibold())
                    .color(theme.text_primary),
                text(shortcut)
                    .size(11.5)
                    .font(fonts.mono())
                    .color(theme.text_muted),
            ]
            .spacing(4),
        )
        .width(Length::Fill)
        .padding([14, 16])
        .style(outline_button_style(theme))
        .on_press(msg)
    };

    let actions = row![
        action_card("Open Workspace", "Ctrl+Shift+O", Message::OpenFolderDialog),
        action_card("Open File", "Ctrl+O", Message::OpenFileDialog),
        action_card("New Document", "Ctrl+N", Message::NewTab),
    ]
    .spacing(12)
    .width(Length::Fill);

    let mut content = column![
        text("Penna")
            .size(34)
            .font(fonts.sans_bold())
            .color(theme.text_primary),
        text("Pure-Rust Native Markdown Viewer & Editor")
            .size(14.5)
            .font(fonts.sans())
            .color(theme.text_secondary),
        container(actions).padding(Padding {
            top: 10.0,
            right: 0.0,
            bottom: 8.0,
            left: 0.0,
        }),
    ]
    .spacing(6);

    let ws_col = render_recent_workspaces_column(app, theme);
    let files_col = render_recent_files_column(app, theme);

    content = content
        .push(
            container(row![ws_col, files_col].spacing(24).width(Length::Fill)).padding(Padding {
                top: 8.0,
                right: 0.0,
                bottom: 8.0,
                left: 0.0,
            }),
        )
        .push(rule::horizontal(1).style(subtle_rule_style(theme)))
        .push(
            text("Tip: Drag & drop any folder or .md file into this window to open it.")
                .size(12)
                .font(fonts.sans())
                .color(theme.text_muted),
        );

    let card = container(content)
        .max_width(760.0)
        .width(Length::Fill)
        .padding(28)
        .style(move |_| iced::widget::container::Style {
            background: Some(theme.bg_surface.into()),
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: border::rounded(12.0).radius,
            },
            ..Default::default()
        });

    scrollable(
        container(card)
            .width(Length::Fill)
            .padding([36, 24])
            .center_x(Length::Fill),
    )
    .direction(scrollable::Direction::Vertical(thin_scrollbar()))
    .style(subtle_scrollable_style(theme))
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn render_recent_workspaces_column(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let recent_ws: Vec<_> = app
        .config
        .recent_workspaces
        .iter()
        .filter(|p| p.is_dir())
        .take(6)
        .collect();

    let mut ws_col = column![
        text("RECENT WORKSPACES")
            .size(11.5)
            .font(fonts.sans_bold())
            .color(theme.text_muted),
        rule::horizontal(1).style(subtle_rule_style(theme)),
    ]
    .spacing(6)
    .width(Length::Fill);

    if recent_ws.is_empty() {
        ws_col = ws_col.push(
            text("No recent workspaces yet.")
                .size(12.5)
                .font(fonts.sans())
                .color(theme.text_muted),
        );
    } else {
        for ws in recent_ws {
            let name = ws.file_name().map_or_else(
                || ws.to_string_lossy().into_owned(),
                |n| n.to_string_lossy().into_owned(),
            );
            let full = truncate_path_label(ws, 46);
            ws_col = ws_col.push(
                button(
                    column![
                        text(name)
                            .size(13)
                            .font(fonts.sans_semibold())
                            .color(theme.text_primary),
                        text(full)
                            .size(11)
                            .font(fonts.mono())
                            .color(theme.text_muted),
                    ]
                    .spacing(1),
                )
                .width(Length::Fill)
                .padding([6, 10])
                .style(ghost_button_style(theme, false))
                .on_press(Message::OpenWorkspaceFolder(ws.clone())),
            );
        }
    }
    ws_col.into()
}

fn render_recent_files_column(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let recent_files: Vec<_> = app
        .config
        .recent_files
        .iter()
        .filter(|p| p.is_file())
        .take(8)
        .collect();

    let mut files_col = column![
        text("RECENT FILES")
            .size(11.5)
            .font(fonts.sans_bold())
            .color(theme.text_muted),
        rule::horizontal(1).style(subtle_rule_style(theme)),
    ]
    .spacing(6)
    .width(Length::Fill);

    if recent_files.is_empty() {
        files_col = files_col.push(
            text("No recent files yet.")
                .size(12.5)
                .font(fonts.sans())
                .color(theme.text_muted),
        );
    } else {
        for file in recent_files {
            let name = file.file_name().map_or_else(
                || file.to_string_lossy().into_owned(),
                |n| n.to_string_lossy().into_owned(),
            );
            let parent = file
                .parent()
                .map_or_else(String::new, |p| truncate_path_label(p, 46));
            files_col = files_col.push(
                button(
                    column![
                        text(name)
                            .size(13)
                            .font(fonts.sans_semibold())
                            .color(theme.text_primary),
                        text(parent)
                            .size(11)
                            .font(fonts.mono())
                            .color(theme.text_muted),
                    ]
                    .spacing(1),
                )
                .width(Length::Fill)
                .padding([6, 10])
                .style(ghost_button_style(theme, false))
                .on_press(Message::OpenWorkspaceFile(file.clone())),
            );
        }
    }
    files_col.into()
}

fn truncate_path_label(path: &std::path::Path, max_chars: usize) -> String {
    let text = path.to_string_lossy();
    let count = text.chars().count();
    if count <= max_chars {
        return text.into_owned();
    }
    let keep = max_chars.saturating_sub(3);
    let tail: String = text.chars().skip(count.saturating_sub(keep)).collect();
    format!("...{tail}")
}

/// Renders the Find & Replace bar beneath the top bar (`Ctrl+F` / `Ctrl+H`).
pub(crate) fn render_search_bar(
    app: &PennaApp,
    theme: PennaTheme,
    show_replace: bool,
) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let count_text = if app.search_query.is_empty() {
        "0 matches".to_string()
    } else {
        format!("{} matches", app.tab().search_matches.len())
    };

    let find_row = row![
        text("Find:")
            .size(13)
            .font(fonts.sans_semibold())
            .color(theme.text_secondary),
        text_input("Search document...", &app.search_query)
            .on_input(Message::SearchQueryChanged)
            .width(Length::Fixed(260.0))
            .size(13),
        text(count_text)
            .size(12.5)
            .font(fonts.mono())
            .color(theme.text_muted),
        button(text("Replace").size(12).font(fonts.sans()))
            .padding([3, 8])
            .style(ghost_button_style(theme, show_replace))
            .on_press(Message::ToggleReplace),
        space::horizontal(),
        button(text("Close").size(12).font(fonts.sans()))
            .padding([3, 8])
            .style(outline_button_style(theme))
            .on_press(Message::ToggleSearch),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut content = column![find_row].spacing(6);
    if show_replace {
        content = content.push(
            row![
                text("Replace:")
                    .size(13)
                    .font(fonts.sans_semibold())
                    .color(theme.text_secondary),
                text_input("Replace with...", &app.replace_query)
                    .on_input(Message::ReplaceQueryChanged)
                    .on_submit(Message::ReplaceAllMatches)
                    .width(Length::Fixed(260.0))
                    .size(13),
                button(text("Replace All").size(12).font(fonts.sans_semibold()))
                    .padding([3, 10])
                    .style(outline_button_style(theme))
                    .on_press(Message::ReplaceAllMatches),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }

    container(content)
        .width(Length::Fill)
        .padding([6, 14])
        .style(move |_| iced::widget::container::Style {
            background: Some(theme.bg_elevated.into()),
            ..Default::default()
        })
        .into()
}

/// Renders the open-tabs overflow `"..."` popover anchored at the top-right.
pub(crate) fn render_tab_overflow_popup(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let mut list = column![].spacing(3);
    for (idx, tab) in app.tabs.iter().enumerate() {
        let active = idx == app.active_tab;
        let row_item = row![
            button(
                text(tab.title())
                    .size(12.5)
                    .font(if active {
                        fonts.sans_semibold()
                    } else {
                        fonts.sans()
                    })
                    .color(if active {
                        theme.accent_primary
                    } else {
                        theme.text_primary
                    }),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .style(ghost_button_style(theme, active))
            .on_press(Message::SelectTab(idx)),
            button(text("×").size(12).font(fonts.sans()))
                .padding([4, 7])
                .style(ghost_button_style(theme, false))
                .on_press(Message::CloseTab(idx)),
        ]
        .spacing(4)
        .align_y(Alignment::Center);
        list = list.push(row_item);
    }

    let card = container(
        column![
            text(format!("OPEN TABS ({})", app.tabs.len()))
                .size(11)
                .font(fonts.sans_bold())
                .color(theme.text_muted),
            rule::horizontal(1).style(subtle_rule_style(theme)),
            scrollable(list)
                .direction(scrollable::Direction::Vertical(thin_scrollbar()))
                .style(subtle_scrollable_style(theme))
                .height(Length::Shrink),
        ]
        .spacing(6),
    )
    .width(Length::Fixed(280.0))
    .max_height(360.0)
    .padding(10)
    .style(move |_| popup_card_style(theme));

    let positioned = container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(Alignment::Start)
        .padding(Padding {
            top: 38.0,
            right: 48.0,
            bottom: 0.0,
            left: 0.0,
        });

    mouse_area(positioned).on_press(Message::ClosePopup).into()
}

/// Renders the bottom-left `☰` hamburger program menu anchored above the status bar.
pub(crate) fn render_hamburger_menu_popup(
    app: &PennaApp,
    theme: PennaTheme,
) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let menu_item = |label: &'static str, shortcut: &'static str, msg: Message| {
        button(
            row![
                text(label)
                    .size(12.5)
                    .font(fonts.sans())
                    .color(theme.text_primary),
                space::horizontal(),
                text(shortcut)
                    .size(11)
                    .font(fonts.mono())
                    .color(theme.text_muted),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([5, 10])
        .style(ghost_button_style(theme, false))
        .on_press(msg)
    };

    let card = container(
        column![
            menu_item("New Document", "Ctrl+N", Message::NewTab),
            menu_item("Open File...", "Ctrl+O", Message::OpenFileDialog),
            menu_item(
                "Open Workspace...",
                "Ctrl+Shift+O",
                Message::OpenFolderDialog
            ),
            menu_item("Save", "Ctrl+S", Message::SaveDocument),
            menu_item("Save As...", "Ctrl+Shift+S", Message::SaveDocumentAs),
            rule::horizontal(1).style(subtle_rule_style(theme)),
            menu_item("Export HTML...", "", Message::ExportHtml),
            menu_item("Export PDF...", "", Message::ExportPdf),
            rule::horizontal(1).style(subtle_rule_style(theme)),
            menu_item("Quick Open...", "Ctrl+P", Message::OpenQuickOpen),
            menu_item("Start / Welcome", "", Message::ShowWelcome),
            menu_item("Toggle Files Sidebar", "Ctrl+B", Message::ToggleSidebar),
            menu_item("Toggle Outline TOC", "Ctrl+Shift+L", Message::ToggleToc),
            menu_item("Find & Replace", "Ctrl+H", Message::ToggleReplace),
            rule::horizontal(1).style(subtle_rule_style(theme)),
            menu_item("Settings...", "Ctrl+,", Message::OpenSettings),
            menu_item("Quit", "", Message::RequestAppClose),
        ]
        .spacing(2),
    )
    .width(Length::Fixed(248.0))
    .padding(8)
    .style(move |_| popup_card_style(theme));

    let positioned = container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Start)
        .align_y(Alignment::End)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: 34.0,
            left: 10.0,
        });

    mouse_area(positioned).on_press(Message::ClosePopup).into()
}

/// Renders the bottom-right `Width` selector popover anchored above the status bar.
pub(crate) fn render_width_menu_popup(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let width_item = |label: &'static str, detail: &'static str, preset: ReadableWidth| {
        let active = app.config.readable_width == preset;
        let check = if active { "✓" } else { " " };
        button(
            row![
                text(check)
                    .size(12)
                    .font(fonts.mono())
                    .color(theme.accent_primary),
                text(label)
                    .size(12.5)
                    .font(if active {
                        fonts.sans_semibold()
                    } else {
                        fonts.sans()
                    })
                    .color(theme.text_primary),
                space::horizontal(),
                text(detail)
                    .size(11)
                    .font(fonts.mono())
                    .color(theme.text_muted),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([5, 10])
        .style(ghost_button_style(theme, active))
        .on_press(Message::SetReadableWidth(preset))
    };

    let card = container(
        column![
            text("READABLE WIDTH")
                .size(10.5)
                .font(fonts.sans_bold())
                .color(theme.text_muted),
            rule::horizontal(1).style(subtle_rule_style(theme)),
            width_item("Narrow", "640px", ReadableWidth::Narrow),
            width_item("Medium", "780px", ReadableWidth::Medium),
            width_item("Wide", "960px", ReadableWidth::Wide),
            width_item("Full", "100%", ReadableWidth::Full),
        ]
        .spacing(3),
    )
    .width(Length::Fixed(204.0))
    .padding(8)
    .style(move |_| popup_card_style(theme));

    let positioned = container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(Alignment::End)
        .padding(Padding {
            top: 0.0,
            right: 146.0,
            bottom: 34.0,
            left: 0.0,
        });

    mouse_area(positioned).on_press(Message::ClosePopup).into()
}

/// Renders the dedicated 2-pane Settings modal (`Ctrl+,`).
pub(crate) fn render_settings_modal(
    app: &PennaApp,
    theme: PennaTheme,
    active_section: SettingsSection,
) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let nav_btn = |label: &'static str, section: SettingsSection| {
        let active = active_section == section;
        button(text(label).size(13).font(if active {
            fonts.sans_semibold()
        } else {
            fonts.sans()
        }))
        .width(Length::Fill)
        .padding([7, 10])
        .style(ghost_button_style(theme, active))
        .on_press(Message::SelectSettingsSection(section))
    };

    let sidebar = container(
        column![
            nav_btn("Appearance", SettingsSection::Appearance),
            nav_btn("Typography", SettingsSection::Typography),
            nav_btn("Editor & Layout", SettingsSection::Editor),
            nav_btn("Workspace", SettingsSection::Workspace),
        ]
        .spacing(4),
    )
    .width(Length::Fixed(164.0))
    .height(Length::Fill)
    .padding(8)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_surface.into()),
        border: Border {
            color: theme.border_subtle,
            width: 1.0,
            radius: border::rounded(8.0).radius,
        },
        ..Default::default()
    });

    let body = match active_section {
        SettingsSection::Appearance => render_settings_appearance(app, theme),
        SettingsSection::Typography => render_settings_typography(app, theme),
        SettingsSection::Editor => render_settings_editor(app, theme),
        SettingsSection::Workspace => render_settings_workspace(app, theme),
    };

    let header = row![
        text("Settings")
            .size(16)
            .font(fonts.sans_bold())
            .color(theme.text_primary),
        space::horizontal(),
        button(text("Close (Esc)").size(12).font(fonts.sans()))
            .padding([4, 10])
            .style(outline_button_style(theme))
            .on_press(Message::CloseModal),
    ]
    .align_y(Alignment::Center);

    let card = container(
        column![
            header,
            rule::horizontal(1).style(subtle_rule_style(theme)),
            row![
                sidebar,
                scrollable(container(body).padding([4, 8]).width(Length::Fill))
                    .direction(scrollable::Direction::Vertical(thin_scrollbar()))
                    .style(subtle_scrollable_style(theme))
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .spacing(16)
            .height(Length::Fill),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(720.0))
    .height(Length::Fixed(500.0))
    .padding(18)
    .style(move |_| popup_card_style(theme));

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .padding(32)
        .style(|_| iced::widget::container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.60).into()),
            ..Default::default()
        })
        .into()
}

fn render_settings_appearance(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let choice = |label: &'static str, active: bool, msg: Message| {
        button(text(label).size(12.5).font(fonts.sans()))
            .padding([5, 12])
            .style(ghost_button_style(theme, active))
            .on_press(msg)
    };

    column![
        settings_heading("Titlebar Style", theme, fonts),
        row![
            choice(
                "Compact (Default)",
                app.config.titlebar_style == TitlebarStyle::Compact,
                Message::SetTitlebarStyle(TitlebarStyle::Compact),
            ),
            choice(
                "Native OS",
                app.config.titlebar_style == TitlebarStyle::Native,
                Message::SetTitlebarStyle(TitlebarStyle::Native),
            ),
        ]
        .spacing(8),
        settings_heading("Color Theme", theme, fonts),
        row![
            choice(
                "System",
                app.config.theme == ThemeSetting::System,
                Message::SetThemeSetting(ThemeSetting::System),
            ),
            choice(
                "Light",
                app.config.theme == ThemeSetting::Light,
                Message::SetThemeSetting(ThemeSetting::Light),
            ),
            choice(
                "Dark",
                app.config.theme == ThemeSetting::Dark,
                Message::SetThemeSetting(ThemeSetting::Dark),
            ),
        ]
        .spacing(8),
        settings_heading("Tab Bar Scrollbar", theme, fonts),
        row![
            choice(
                "Hidden (Wheel Scroll, Default)",
                app.config.tab_scrollbar == TabScrollbarMode::Hidden,
                Message::SetTabScrollbarMode(TabScrollbarMode::Hidden),
            ),
            choice(
                "Thin (3px)",
                app.config.tab_scrollbar == TabScrollbarMode::Thin,
                Message::SetTabScrollbarMode(TabScrollbarMode::Thin),
            ),
        ]
        .spacing(8),
    ]
    .spacing(10)
    .into()
}

fn render_settings_typography(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let mut prose_row = row![].spacing(6);
    for preset in PROSE_PRESETS {
        let active = app.config.prose_font.eq_ignore_ascii_case(preset.id);
        prose_row = prose_row.push(
            button(text(preset.label).size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(ghost_button_style(theme, active))
                .on_press(Message::SelectProseFont(preset.id.to_string())),
        );
    }

    let mut mono_row = row![].spacing(6);
    for preset in MONO_PRESETS {
        let active = app.config.mono_font.eq_ignore_ascii_case(preset.id);
        mono_row = mono_row.push(
            button(text(preset.label).size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(ghost_button_style(theme, active))
                .on_press(Message::SelectMonoFont(preset.id.to_string())),
        );
    }

    column![
        settings_heading("Prose Font", theme, fonts),
        prose_row,
        row![
            text_input("Custom prose font...", &app.custom_prose_input)
                .on_input(Message::CustomProseInputChanged)
                .on_submit(Message::ApplyCustomProseFont)
                .width(Length::Fixed(240.0))
                .size(12.5),
            button(text("Apply").size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::ApplyCustomProseFont),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        settings_heading("Code Monospace Font", theme, fonts),
        mono_row,
        row![
            text_input("Custom mono font...", &app.custom_mono_input)
                .on_input(Message::CustomMonoInputChanged)
                .on_submit(Message::ApplyCustomMonoFont)
                .width(Length::Fixed(240.0))
                .size(12.5),
            button(text("Apply").size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::ApplyCustomMonoFont),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        settings_heading("Font Size & Line Height", theme, fonts),
        row![
            button(text("A-").size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::AdjustFontSize(-1)),
            text(format!("{}px", app.config.font_size_px))
                .size(12.5)
                .font(fonts.mono())
                .color(theme.text_primary),
            button(text("A+").size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::AdjustFontSize(1)),
            space::horizontal(),
            button(text("-").size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::AdjustLineHeight(-0.1)),
            text(format!("Line {:.1}", app.config.line_height))
                .size(12.5)
                .font(fonts.mono())
                .color(theme.text_primary),
            button(text("+").size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::AdjustLineHeight(0.1)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        text("Custom .ttf/.otf fonts in %APPDATA%\\Penna\\fonts\\ are loaded automatically.")
            .size(11.5)
            .font(fonts.sans())
            .color(theme.text_muted),
    ]
    .spacing(10)
    .into()
}

fn render_settings_editor(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let width_btn = |label: &'static str, preset: ReadableWidth| {
        button(text(label).size(12.5).font(fonts.sans()))
            .padding([5, 12])
            .style(ghost_button_style(
                theme,
                app.config.readable_width == preset,
            ))
            .on_press(Message::SetReadableWidth(preset))
    };

    column![
        settings_heading("Readable Document Width", theme, fonts),
        row![
            width_btn("Narrow (640px)", ReadableWidth::Narrow),
            width_btn("Medium (780px)", ReadableWidth::Medium),
            width_btn("Wide (960px)", ReadableWidth::Wide),
            width_btn("Full (100%)", ReadableWidth::Full),
        ]
        .spacing(8),
        settings_heading("Code Blocks", theme, fonts),
        button(
            text(if app.config.show_code_line_numbers {
                "Line Numbers: On"
            } else {
                "Line Numbers: Off"
            })
            .size(12.5)
            .font(fonts.sans()),
        )
        .padding([5, 12])
        .style(ghost_button_style(theme, app.config.show_code_line_numbers))
        .on_press(Message::ToggleCodeLineNumbers),
    ]
    .spacing(10)
    .into()
}

fn render_settings_workspace(app: &PennaApp, theme: PennaTheme) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    column![
        settings_heading("Dropped Image Assets Folder", theme, fonts),
        row![
            text_input("assets", &app.assets_dir_input)
                .on_input(Message::AssetsDirInputChanged)
                .on_submit(Message::ApplyAssetsDir)
                .width(Length::Fixed(220.0))
                .size(12.5),
            button(text("Apply").size(12).font(fonts.sans()))
                .padding([4, 10])
                .style(outline_button_style(theme))
                .on_press(Message::ApplyAssetsDir),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        settings_heading("History", theme, fonts),
        button(
            text("Clear Recent Workspaces & Files")
                .size(12.5)
                .font(fonts.sans())
        )
        .padding([5, 12])
        .style(outline_button_style(theme))
        .on_press(Message::ClearRecentHistory),
    ]
    .spacing(10)
    .into()
}

fn settings_heading(
    title: &'static str,
    theme: PennaTheme,
    fonts: ActiveFonts,
) -> Element<'static, Message> {
    container(
        text(title)
            .size(12)
            .font(fonts.sans_bold())
            .color(theme.text_secondary),
    )
    .padding(Padding {
        top: 6.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    })
    .into()
}

fn popup_card_style(theme: PennaTheme) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(theme.bg_elevated.into()),
        border: Border {
            color: theme.border_subtle,
            width: 1.0,
            radius: border::rounded(10.0).radius,
        },
        ..Default::default()
    }
}

/// Renders the `Ctrl+P` Quick Open fuzzy file palette modal.
pub(crate) fn render_quick_open_modal<'a>(
    app: &'a PennaApp,
    theme: PennaTheme,
    query: &'a str,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let mut matches: Vec<(i32, &penna_fs::WorkspaceEntry)> = app
        .workspace_files
        .iter()
        .filter(|e| !e.is_dir)
        .filter_map(|e| fuzzy_score(query, &e.rel_path).map(|s| (s, e)))
        .collect();
    matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.rel_path.cmp(&b.1.rel_path)));

    let mut list_col = column![].spacing(4);
    for (_, entry) in matches.into_iter().take(12) {
        let path = entry.path.clone();
        list_col = list_col.push(
            button(
                text(&entry.rel_path)
                    .size(13)
                    .font(fonts.mono())
                    .color(theme.text_primary),
            )
            .width(Length::Fill)
            .padding([6, 10])
            .style(ghost_button_style(theme, false))
            .on_press(Message::OpenWorkspaceFile(path)),
        );
    }

    let modal_card = container(
        column![
            row![
                text("Quick Open (Ctrl+P)")
                    .size(13)
                    .font(fonts.sans_semibold())
                    .color(theme.text_secondary),
                space::horizontal(),
                button(text("Esc").size(11.5).font(fonts.mono()))
                    .padding([2, 8])
                    .style(outline_button_style(theme))
                    .on_press(Message::CloseModal),
            ]
            .align_y(Alignment::Center),
            text_input("Type filename to open...", query)
                .on_input(Message::QuickOpenQueryChanged)
                .on_submit(Message::QuickOpenSubmit)
                .padding(8)
                .size(14),
            scrollable(list_col)
                .direction(scrollable::Direction::Vertical(thin_scrollbar()))
                .style(subtle_scrollable_style(theme))
                .height(Length::Fixed(260.0)),
        ]
        .spacing(10),
    )
    .width(Length::Fixed(540.0))
    .padding(16)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_elevated.into()),
        border: Border {
            color: theme.border_subtle,
            width: 1.0,
            radius: border::rounded(10.0).radius,
        },
        ..Default::default()
    });

    container(modal_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Start)
        .padding(Padding {
            top: 84.0,
            right: 24.0,
            bottom: 24.0,
            left: 24.0,
        })
        .style(|_| iced::widget::container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.55).into()),
            ..Default::default()
        })
        .into()
}

/// Renders the image Lightbox modal overlay (`PRD-02` `F-01.7`).
pub(crate) fn render_lightbox_modal<'a>(
    theme: PennaTheme,
    fonts: ActiveFonts,
    title: &'a str,
    handle: &'a Handle,
    width: u32,
    height: u32,
) -> Element<'a, Message> {
    let header = row![
        text(format!("{title}  ({width} × {height})"))
            .size(13)
            .font(fonts.sans_semibold())
            .color(theme.text_primary),
        space::horizontal(),
        button(text("Close (Esc)").size(12).font(fonts.sans()))
            .padding([4, 10])
            .style(outline_button_style(theme))
            .on_press(Message::CloseModal),
    ]
    .align_y(Alignment::Center);

    let card = container(
        column![
            header,
            rule::horizontal(1).style(subtle_rule_style(theme)),
            container(image(handle.clone()).width(Length::Fill))
                .width(Length::Fill)
                .align_x(Alignment::Center),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(860.0))
    .padding(16)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_elevated.into()),
        border: Border {
            color: theme.border_subtle,
            width: 1.0,
            radius: border::rounded(10.0).radius,
        },
        ..Default::default()
    });

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .padding(32)
        .style(|_| iced::widget::container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.75).into()),
            ..Default::default()
        })
        .into()
}

/// Renders the unsaved-changes confirmation modal before closing a dirty tab or window.
pub(crate) fn render_unsaved_confirm_modal(
    app: &PennaApp,
    theme: PennaTheme,
    pending: PendingClose,
) -> Element<'_, Message> {
    let fonts = app.active_fonts;
    let prompt = match pending {
        PendingClose::Tab(idx) => {
            let title = app.tabs.get(idx).map_or_else(
                || "Untitled.md".to_string(),
                crate::tabs::DocumentTab::title,
            );
            format!(
                "Save changes to \"{}\" before closing?",
                title.trim_end_matches('*')
            )
        }
        PendingClose::Window(_) => {
            let dirty_count = app.tabs.iter().filter(|t| t.buffer.is_dirty()).count();
            if dirty_count == 1 {
                "You have 1 tab with unsaved changes. Save before exiting?".to_string()
            } else {
                format!("You have {dirty_count} tabs with unsaved changes. Save before exiting?")
            }
        }
    };

    let actions = row![
        space::horizontal(),
        button(text("Cancel").size(12.5).font(fonts.sans()))
            .padding([6, 12])
            .style(ghost_button_style(theme, false))
            .on_press(Message::ConfirmCloseCancel),
        button(text("Don't Save").size(12.5).font(fonts.sans()))
            .padding([6, 12])
            .style(outline_button_style(theme))
            .on_press(Message::ConfirmCloseDiscard),
        button(text("Save").size(12.5).font(fonts.sans_semibold()))
            .padding([6, 14])
            .style(ghost_button_style(theme, true))
            .on_press(Message::ConfirmCloseSave),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let card = container(
        column![
            text("Unsaved Changes")
                .size(16)
                .font(fonts.sans_bold())
                .color(theme.text_primary),
            text(prompt)
                .size(13.5)
                .font(fonts.sans())
                .color(theme.text_secondary),
            actions,
        ]
        .spacing(14),
    )
    .width(Length::Fixed(460.0))
    .padding(20)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg_elevated.into()),
        border: Border {
            color: theme.border_subtle,
            width: 1.0,
            radius: border::rounded(10.0).radius,
        },
        ..Default::default()
    });

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .padding(32)
        .style(|_| iced::widget::container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.60).into()),
            ..Default::default()
        })
        .into()
}

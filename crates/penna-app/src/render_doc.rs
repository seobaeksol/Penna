use iced::border;
use iced::font::{Style as FontStyle, Weight};
use iced::widget::{
    Id, button, checkbox, column, container, image, rich_text, row, rule, scrollable, space, span,
    stack, text, text_editor,
};
use iced::{Alignment, Border, Color, Element, Font, Length, Padding};
use penna_core::{
    BlockKind, BlockNode, ColumnAlign, Frontmatter, InlineNode, ListItem, TocItem, plain_text,
};
use penna_render::{AssetKind, SyntaxHighlighter, ThemeMode};

use crate::fonts::ActiveFonts;
use crate::state::{CachedAsset, Message, PennaApp};
use crate::theme::{
    PennaTheme, checkbox_style, ghost_button_style, outline_button_style, pill_button_style,
    subtle_rule_style, subtle_scrollable_style, thin_code_scrollbar, thin_scrollbar,
};

/// Stable widget ID for the main document scrollable container (for TOC jump navigation).
pub(crate) fn doc_scroll_id() -> Id {
    Id::new("penna-doc-scroll")
}

/// Renders the scrollable Markdown document canvas (`PRD-03` typography & tokens).
pub(crate) fn render_document<'a>(app: &'a PennaApp, theme: PennaTheme) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let doc = &app.tab().doc;
    let mut items: Vec<Element<'a, Message>> = Vec::new();

    if let Some(fm) = &doc.frontmatter {
        items.push(render_frontmatter(fm, theme, fonts));
    }

    for block in &doc.blocks {
        items.push(render_block(block, app, theme));
    }

    append_footnotes_items(&doc.footnotes, app, theme, fonts, &mut items);
    wrap_scrollable_doc(items, app, theme)
}

/// Renders Live Hybrid Mode (`PRD-02` `F-02.5`): click any block to edit inline, with Table helpers.
pub(crate) fn render_live_document<'a>(
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let tab = app.tab();
    let doc = &tab.doc;
    let mut items: Vec<Element<'a, Message>> = Vec::new();

    if let Some(fm) = &doc.frontmatter {
        items.push(render_frontmatter(fm, theme, fonts));
    }

    for (idx, block) in doc.blocks.iter().enumerate() {
        if tab.editing_block == Some(idx) {
            items.push(render_live_block_editor(app, block, theme));
        } else {
            let rendered = render_block(block, app, theme);
            let edit_btn = button(text(app.tr().edit_btn).size(11.5).font(fonts.sans()))
                .padding([2, 8])
                .style(ghost_button_style(theme, false))
                .on_press(Message::StartLiveBlockEdit(idx));
            items.push(
                row![container(rendered).width(Length::Fill), edit_btn]
                    .spacing(8)
                    .align_y(Alignment::Start)
                    .width(Length::Fill)
                    .into(),
            );
        }
    }

    append_footnotes_items(&doc.footnotes, app, theme, fonts, &mut items);
    wrap_scrollable_doc(items, app, theme)
}

fn render_live_block_editor<'a>(
    app: &'a PennaApp,
    block: &'a BlockNode,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let t = app.tr();
    let tab = app.tab();
    let mut controls = row![
        text(t.live_edit_badge)
            .size(11)
            .font(fonts.sans_bold())
            .color(theme.accent_primary),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if matches!(block.kind, BlockKind::Table { .. }) {
        controls = controls
            .push(
                button(text(t.table_add_row).size(11.5).font(fonts.sans()))
                    .padding([2, 8])
                    .style(outline_button_style(theme))
                    .on_press(Message::LiveTableAddRow),
            )
            .push(
                button(text(t.table_add_col).size(11.5).font(fonts.sans()))
                    .padding([2, 8])
                    .style(outline_button_style(theme))
                    .on_press(Message::LiveTableAddCol),
            )
            .push(
                button(text(t.table_format).size(11.5).font(fonts.sans()))
                    .padding([2, 8])
                    .style(outline_button_style(theme))
                    .on_press(Message::LiveTableFormat),
            );
    }

    controls = controls
        .push(space::horizontal())
        .push(
            button(text(t.cancel_btn).size(11.5).font(fonts.sans()))
                .padding([2, 8])
                .style(outline_button_style(theme))
                .on_press(Message::CancelLiveBlockEdit),
        )
        .push(
            button(text(t.done_btn).size(11.5).font(fonts.sans_semibold()))
                .padding([2, 10])
                .style(outline_button_style(theme))
                .on_press(Message::CommitLiveBlockEdit),
        );

    let line_count = tab.block_editor_content.line_count().clamp(3, 14);
    let editor_h = (line_count as f32) * 22.0 + 18.0;
    let editor = text_editor(&tab.block_editor_content)
        .on_action(Message::LiveBlockAction)
        .font(fonts.mono())
        .size(13.5)
        .height(Length::Fixed(editor_h));

    container(column![controls, editor].spacing(8))
        .width(Length::Fill)
        .padding([10, 14])
        .style(move |_| bordered_box(theme.bg_surface, theme.accent_primary, 8.0, 1.5))
        .into()
}

fn append_footnotes_items<'a>(
    footnotes: &'a [penna_core::FootnoteDef],
    app: &'a PennaApp,
    theme: PennaTheme,
    fonts: ActiveFonts,
    items: &mut Vec<Element<'a, Message>>,
) {
    if footnotes.is_empty() {
        return;
    }
    items.push(rule::horizontal(1).style(subtle_rule_style(theme)).into());
    for (idx, note) in footnotes.iter().enumerate() {
        let mut note_blocks = column![].spacing(4).width(Length::Fill);
        for inner in &note.blocks {
            note_blocks = note_blocks.push(render_block(inner, app, theme));
        }
        items.push(
            row![
                text(format!("{}.", idx + 1))
                    .size(14.0)
                    .font(fonts.sans())
                    .color(theme.text_secondary),
                note_blocks,
                text("↩")
                    .size(14.0)
                    .font(fonts.sans())
                    .color(theme.accent_primary),
            ]
            .spacing(8)
            .align_y(Alignment::Start)
            .width(Length::Fill)
            .into(),
        );
    }
}

fn wrap_scrollable_doc<'a>(
    items: Vec<Element<'a, Message>>,
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let max_w = app
        .config
        .readable_width
        .max_width_px()
        .map_or(Length::Fill, |w| Length::Fixed(w as f32));

    let body = column(items).spacing(14).width(max_w);
    let centered = container(body)
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .padding([28, 36]);

    scrollable(
        container(centered)
            .width(Length::Fill)
            .style(move |_| panel_bg(theme.bg_canvas)),
    )
    .id(doc_scroll_id())
    .direction(scrollable::Direction::Vertical(thin_scrollbar()))
    .style(subtle_scrollable_style(theme))
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

/// Renders the clickable Table of Contents outline sidebar (`PRD-02` `F-03.2`).
pub(crate) fn render_toc_panel<'a>(
    toc: &'a [TocItem],
    header_label: &'static str,
    theme: PennaTheme,
    fonts: ActiveFonts,
) -> Element<'a, Message> {
    let mut rows: Vec<Element<'a, Message>> = vec![
        text(header_label)
            .size(11)
            .font(fonts.sans_bold())
            .color(theme.text_muted)
            .into(),
        rule::horizontal(1).style(subtle_rule_style(theme)).into(),
    ];

    for item in toc {
        if item.level > 4 {
            continue;
        }
        let indent = f32::from(item.level.saturating_sub(1)) * 12.0;
        let offset = item.source_span.start;
        let label = text(&item.title)
            .size(13)
            .font(if item.level <= 2 {
                fonts.sans_semibold()
            } else {
                fonts.sans()
            })
            .color(theme.text_secondary);

        rows.push(
            button(container(label).padding(Padding {
                top: 2.0,
                right: 4.0,
                bottom: 2.0,
                left: indent,
            }))
            .width(Length::Fill)
            .padding([3, 6])
            .style(ghost_button_style(theme, false))
            .on_press(Message::JumpToOffset(offset))
            .into(),
        );
    }

    container(
        scrollable(column(rows).spacing(2))
            .direction(scrollable::Direction::Vertical(thin_scrollbar()))
            .style(subtle_scrollable_style(theme))
            .height(Length::Fill),
    )
    .width(Length::Fixed(248.0))
    .height(Length::Fill)
    .padding(12)
    .style(move |_| bordered_box(theme.bg_surface, theme.border_subtle, 0.0, 1.0))
    .into()
}

fn render_frontmatter(
    fm: &Frontmatter,
    theme: PennaTheme,
    fonts: ActiveFonts,
) -> Element<'_, Message> {
    let mut pairs = column![].spacing(8);

    for (k, v) in &fm.entries {
        pairs = pairs.push(
            row![
                container(
                    text(k)
                        .size(13.5)
                        .font(fonts.sans())
                        .color(theme.text_muted)
                )
                .width(Length::Fixed(76.0)),
                text(v)
                    .size(13.5)
                    .font(fonts.sans())
                    .color(theme.text_primary),
            ]
            .spacing(8)
            .align_y(Alignment::Start),
        );
    }

    container(pairs)
        .width(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: 8.0,
            left: 0.0,
        })
        .into()
}

fn render_block<'a>(
    block: &'a BlockNode,
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    render_block_with_tone(block, app, theme, false)
}

fn render_block_with_tone<'a>(
    block: &'a BlockNode,
    app: &'a PennaApp,
    theme: PennaTheme,
    dimmed: bool,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let body_size = f32::from(app.config.font_size_px) - 0.5;
    let scale = f32::from(app.config.font_size_px) / 16.0;
    let prose_color = if dimmed {
        theme.text_muted
    } else {
        theme.text_primary
    };
    match &block.kind {
        BlockKind::Heading { level, inlines, .. } => {
            render_heading(*level, inlines, theme, fonts, scale)
        }
        BlockKind::Paragraph(inlines) => {
            if let [InlineNode::Image { url, alt, .. }] = inlines.as_slice()
                && let Some(CachedAsset::Ready { handle, width }) =
                    app.lookup_asset(AssetKind::LocalImage, url)
            {
                let display_w = ((*width as f32) / 1.5).clamp(48.0, 720.0);
                let caption = if alt.is_empty() {
                    url.clone()
                } else {
                    alt.clone()
                };
                return button(
                    container(image(handle.clone()).width(Length::Fixed(display_w)))
                        .width(Length::Fill)
                        .align_x(Alignment::Center),
                )
                .padding(0)
                .style(ghost_button_style(theme, false))
                .on_press(Message::OpenLightbox {
                    title: caption,
                    key_source: url.clone(),
                })
                .into();
            }
            render_inlines(inlines, body_size, prose_color, theme, false, fonts)
        }
        BlockKind::Alert { kind, blocks } => render_alert(*kind, blocks, app, theme),
        BlockKind::BlockQuote(blocks) => render_blockquote(blocks, app, theme),
        BlockKind::CodeBlock { language, code } => {
            render_code_block(block.id, language.as_deref(), code, app, theme)
        }
        BlockKind::MathBlock { latex } => {
            render_async_asset(AssetKind::MathBlock, latex, app.tr().asset_math, app, theme)
        }
        BlockKind::MermaidBlock { source } => render_async_asset(
            AssetKind::Mermaid,
            source,
            app.tr().asset_mermaid,
            app,
            theme,
        ),
        BlockKind::Carousel { slides } => render_carousel(block.id, slides, app, theme),
        BlockKind::List {
            ordered,
            start_number,
            items,
        } => render_list(*ordered, *start_number, items, app, theme),
        BlockKind::Table {
            alignments,
            headers,
            rows,
        } => render_table(alignments, headers, rows, theme, fonts),
        BlockKind::ThematicBreak => container(rule::horizontal(1).style(subtle_rule_style(theme)))
            .padding([8, 0])
            .width(Length::Fill)
            .into(),
        BlockKind::HtmlBlock(raw) => container(
            text(raw.trim())
                .size(13)
                .font(fonts.mono())
                .color(theme.text_muted),
        )
        .padding([10, 14])
        .style(move |_| bordered_box(theme.bg_surface, theme.border_subtle, 6.0, 1.0))
        .into(),
    }
}

fn render_heading(
    level: u8,
    inlines: &[InlineNode],
    theme: PennaTheme,
    fonts: ActiveFonts,
    scale: f32,
) -> Element<'_, Message> {
    let (base_size, top_pad) = match level {
        1 => (28.0, 4.0),
        2 => (22.0, 18.0),
        3 => (18.5, 10.0),
        4 => (16.0, 6.0),
        _ => (14.0, 2.0),
    };
    let size = (base_size * scale).round();
    let color = if level >= 6 {
        theme.text_secondary
    } else {
        theme.text_primary
    };
    let heading_elem = render_inlines(inlines, size, color, theme, true, fonts);

    container(heading_elem)
        .padding(Padding {
            top: top_pad,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill)
        .into()
}

fn render_alert<'a>(
    kind: penna_core::AlertKind,
    blocks: &'a [BlockNode],
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let style = theme.alert_style(kind);
    let mut inner = column![
        text(style.label)
            .size(12.5)
            .font(fonts.sans_bold())
            .color(style.title)
    ]
    .spacing(6);

    for b in blocks {
        inner = inner.push(render_block(b, app, theme));
    }

    let (top_pad, bottom_pad, left_pad, right_pad) = if theme.mode == ThemeMode::Dark {
        (2.0, 2.0, 16.0, 8.0)
    } else {
        (10.0, 10.0, 18.0, 16.0)
    };
    let content_card = container(inner)
        .width(Length::Fill)
        .padding(Padding {
            top: top_pad,
            right: right_pad,
            bottom: bottom_pad,
            left: left_pad,
        })
        .style(move |_| rounded_bg(style.tint, 4.0));

    let left_bar = container(space().width(Length::Fixed(3.0)).height(Length::Fill))
        .style(move |_| rounded_bg(style.border, 1.5));

    stack![content_card, left_bar].into()
}

fn render_blockquote<'a>(
    blocks: &'a [BlockNode],
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let mut inner = column![].spacing(6);
    for b in blocks {
        inner = inner.push(render_block(b, app, theme));
    }

    let content = container(inner)
        .width(Length::Fill)
        .padding(Padding {
            top: 4.0,
            right: 12.0,
            bottom: 4.0,
            left: 16.0,
        })
        .style(move |_| panel_bg(Color::TRANSPARENT));

    let left_bar = container(space().width(Length::Fixed(3.0)).height(Length::Fill))
        .style(move |_| rounded_bg(theme.border_subtle, 2.0));

    stack![content, left_bar].into()
}

fn render_code_block<'a>(
    block_id: u64,
    language: Option<&'a str>,
    code: &'a str,
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let t = app.tr();
    let lang_label = language.unwrap_or("text");
    let copy_label = if app.tab().copied_block_id == Some(block_id) {
        t.copied_btn
    } else {
        t.copy_btn
    };

    let header = row![
        text(lang_label)
            .size(12)
            .font(fonts.mono())
            .color(theme.text_muted),
        space::horizontal(),
        button(text(copy_label).size(12).font(fonts.sans()))
            .padding([3, 8])
            .style(ghost_button_style(theme, false))
            .on_press(Message::CopyCode(block_id, code.to_string())),
    ]
    .align_y(Alignment::Center);

    let highlighted = app.highlighter.highlight(language, code, theme.mode);
    let show_ln = app.config.show_code_line_numbers;
    let mut spans = Vec::new();
    for (idx, line) in highlighted.into_iter().enumerate() {
        if idx > 0 {
            spans.push(span("\n").font(fonts.mono()).line_height(1.55));
        }
        if show_ln {
            spans.push(
                span(format!("{:>3}  ", idx + 1))
                    .font(fonts.mono())
                    .size(12.5)
                    .line_height(1.55)
                    .color(theme.text_muted),
            );
        }
        if line.spans.is_empty() {
            spans.push(span(" ").font(fonts.mono()).line_height(1.55));
        } else {
            for s in line.spans {
                let sp = span(s.text)
                    .font(Font {
                        weight: if s.bold { Weight::Bold } else { Weight::Normal },
                        style: if s.italic {
                            FontStyle::Italic
                        } else {
                            FontStyle::Normal
                        },
                        ..fonts.mono()
                    })
                    .size(13.5)
                    .line_height(1.55)
                    .color(Color::from_rgba8(
                        s.fg.r,
                        s.fg.g,
                        s.fg.b,
                        f32::from(s.fg.a) / 255.0,
                    ));
                spans.push(sp);
            }
        }
    }

    let code_view = rich_text::<String, Message, iced::Theme, iced::Renderer>(spans)
        .on_link_click(Message::OpenLink)
        .font(fonts.mono())
        .size(13.5);

    let code_scroll = scrollable(code_view)
        .direction(scrollable::Direction::Horizontal(thin_code_scrollbar()))
        .style(subtle_scrollable_style(theme));

    container(
        column![
            container(header).padding(Padding {
                top: 8.0,
                right: 14.0,
                bottom: 2.0,
                left: 14.0,
            }),
            container(code_scroll).padding(Padding {
                top: 6.0,
                right: 16.0,
                bottom: 14.0,
                left: 16.0,
            }),
        ]
        .spacing(0),
    )
    .width(Length::Fill)
    .style(move |_| bordered_box(theme.bg_code, theme.border_subtle, 8.0, 1.0))
    .into()
}

fn render_async_asset<'a>(
    kind: AssetKind,
    raw: &'a str,
    label: &'static str,
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    match app.lookup_asset(kind, raw) {
        Some(CachedAsset::Ready { handle, width }) => {
            let display_w = ((*width as f32) / 1.5).clamp(24.0, 740.0);
            if kind == AssetKind::MathBlock {
                container(image(handle.clone()).width(Length::Fixed(display_w)))
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .padding([10, 0])
                    .into()
            } else {
                let card = container(image(handle.clone()).width(Length::Fixed(display_w)))
                    .padding([16, 20])
                    .style(move |_| rounded_bg(theme.bg_surface, 10.0));
                container(card).width(Length::Fill).into()
            }
        }
        Some(CachedAsset::Fallback { reason, raw_source }) => {
            let fallback_src = if raw_source.is_empty() {
                raw
            } else {
                raw_source.as_str()
            };
            let warn = theme.alert_style(penna_core::AlertKind::Warning);
            let warning_card = container(
                row![
                    text("⚠")
                        .size(14.0)
                        .font(fonts.sans_bold())
                        .color(warn.title),
                    text(app.locale.failed_to_render(label, reason))
                        .size(12.5)
                        .font(fonts.mono())
                        .color(theme.text_primary),
                ]
                .spacing(8)
                .align_y(Alignment::Start),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(move |_| bordered_box(theme.bg_surface, theme.border_subtle, 8.0, 1.0));

            let source_card = container(
                text(fallback_src)
                    .size(13.0)
                    .font(fonts.mono())
                    .color(theme.fg_code_pill),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(move |_| bordered_box(theme.bg_code, theme.border_subtle, 8.0, 1.0));

            column![warning_card, source_card].spacing(8).into()
        }
        None | Some(CachedAsset::Pending) => container(
            text(app.locale.rendering_asset(label))
                .size(13)
                .font(fonts.sans())
                .color(theme.text_muted),
        )
        .width(Length::Fill)
        .padding([12, 16])
        .style(move |_| bordered_box(theme.bg_surface, theme.border_subtle, 8.0, 1.0))
        .into(),
    }
}

fn render_carousel<'a>(
    block_id: u64,
    slides: &'a [penna_core::CarouselSlide],
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let fonts = app.active_fonts;
    let t = app.tr();
    if slides.is_empty() {
        return text(t.empty_carousel)
            .size(13)
            .font(fonts.sans())
            .color(theme.text_muted)
            .into();
    }
    let total = slides.len();
    let idx = app
        .tab()
        .carousel_index
        .get(&block_id)
        .copied()
        .unwrap_or(0)
        % total;
    let slide = &slides[idx];

    let prev_enabled = idx > 0;
    let mut prev_btn = button(text(t.previous_btn).size(12.5).font(fonts.sans()))
        .padding([5, 14])
        .style(pill_button_style(theme, prev_enabled));
    if prev_enabled {
        prev_btn = prev_btn.on_press(Message::CarouselStep {
            block_id,
            delta: -1,
            total,
        });
    }

    let next_enabled = idx + 1 < total;
    let mut next_btn = button(text(t.next_btn).size(12.5).font(fonts.sans()))
        .padding([5, 14])
        .style(pill_button_style(theme, next_enabled));
    if next_enabled {
        next_btn = next_btn.on_press(Message::CarouselStep {
            block_id,
            delta: 1,
            total,
        });
    }

    let dots: Vec<Element<'_, Message>> = (0..total)
        .map(|i| {
            let active = i == idx;
            let dot_w = if active { 20.0 } else { 6.0 };
            let dot_col = if active {
                theme.text_primary
            } else {
                theme.text_muted
            };
            container(
                space()
                    .width(Length::Fixed(dot_w))
                    .height(Length::Fixed(6.0)),
            )
            .style(move |_| rounded_bg(dot_col, 3.0))
            .into()
        })
        .collect();

    let nav = row![
        prev_btn,
        space::horizontal(),
        row(dots).spacing(6).align_y(Alignment::Center),
        space::horizontal(),
        next_btn,
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let mut slide_col = column![nav].spacing(14);
    for b in &slide.blocks {
        slide_col = slide_col.push(render_block(b, app, theme));
    }

    container(slide_col)
        .width(Length::Fill)
        .padding([4, 0])
        .into()
}

fn render_list<'a>(
    ordered: bool,
    start_number: u64,
    items: &'a [ListItem],
    app: &'a PennaApp,
    theme: PennaTheme,
) -> Element<'a, Message> {
    let mut col = column![].spacing(6);
    for (idx, item) in items.iter().enumerate() {
        let marker: Element<'a, Message> = match (item.checked, &item.checkbox_span) {
            (Some(is_checked), Some(span_range)) => {
                let target_span = span_range.clone();
                let cb = checkbox(is_checked)
                    .size(16)
                    .style(checkbox_style(theme))
                    .on_toggle(move |_| Message::ToggleCheckbox(target_span.clone()));
                container(cb)
                    .padding(Padding {
                        top: 4.5,
                        right: 0.0,
                        bottom: 0.0,
                        left: 0.0,
                    })
                    .into()
            }
            (Some(is_checked), None) => {
                let cb = checkbox(is_checked).size(16).style(checkbox_style(theme));
                container(cb)
                    .padding(Padding {
                        top: 4.5,
                        right: 0.0,
                        bottom: 0.0,
                        left: 0.0,
                    })
                    .into()
            }
            (None, _) => {
                let bullet = if ordered {
                    format!("{}.", start_number + idx as u64)
                } else {
                    "•".to_string()
                };
                text(bullet)
                    .size(15.5)
                    .font(app.active_fonts.sans())
                    .color(theme.text_secondary)
                    .into()
            }
        };

        let is_done = item.checked == Some(true);
        let mut item_blocks = column![].spacing(4).width(Length::Fill);
        for b in &item.blocks {
            let child_dimmed = is_done && !matches!(b.kind, BlockKind::List { .. });
            item_blocks = item_blocks.push(render_block_with_tone(b, app, theme, child_dimmed));
        }

        col = col.push(
            row![marker, item_blocks]
                .spacing(10)
                .align_y(Alignment::Start)
                .width(Length::Fill),
        );
    }
    container(col).padding([0, 8]).width(Length::Fill).into()
}

fn render_table<'a>(
    alignments: &[ColumnAlign],
    headers: &'a [Vec<InlineNode>],
    rows: &'a [Vec<Vec<InlineNode>>],
    theme: PennaTheme,
    fonts: ActiveFonts,
) -> Element<'a, Message> {
    let mut table_col = column![].spacing(0);

    let header_cells: Vec<Element<'a, Message>> = headers
        .iter()
        .enumerate()
        .map(|(col_idx, cell)| {
            let align = alignments
                .get(col_idx)
                .copied()
                .unwrap_or(ColumnAlign::None);
            let h_align = map_column_alignment(align);
            let cell_box = container(render_inlines_aligned(
                cell,
                14.0,
                theme.text_primary,
                theme,
                true,
                align,
                fonts,
            ))
            .width(Length::FillPortion(1))
            .align_x(h_align)
            .padding([10, 14]);
            table_cell_with_divider(cell_box.into(), col_idx > 0, theme)
        })
        .collect();

    table_col = table_col.push(
        container(row(header_cells).width(Length::Fill))
            .width(Length::Fill)
            .style(move |_| panel_bg(theme.bg_surface)),
    );
    table_col = table_col.push(rule::horizontal(1).style(subtle_rule_style(theme)));

    for (r_idx, r) in rows.iter().enumerate() {
        if r_idx > 0 {
            table_col = table_col.push(rule::horizontal(1).style(subtle_rule_style(theme)));
        }
        let row_bg = if r_idx % 2 == 1 {
            theme.bg_table_stripe
        } else {
            theme.bg_canvas
        };
        let cells: Vec<Element<'a, Message>> = r
            .iter()
            .enumerate()
            .map(|(col_idx, cell)| {
                let align = alignments
                    .get(col_idx)
                    .copied()
                    .unwrap_or(ColumnAlign::None);
                let h_align = map_column_alignment(align);
                let cell_box = container(render_inlines_aligned(
                    cell,
                    14.0,
                    theme.text_primary,
                    theme,
                    false,
                    align,
                    fonts,
                ))
                .width(Length::FillPortion(1))
                .align_x(h_align)
                .padding([10, 14]);
                table_cell_with_divider(cell_box.into(), col_idx > 0, theme)
            })
            .collect();
        table_col = table_col.push(
            container(row(cells).width(Length::Fill))
                .width(Length::Fill)
                .style(move |_| panel_bg(row_bg)),
        );
    }

    container(table_col)
        .width(Length::Fill)
        .style(move |_| bordered_box(theme.bg_canvas, theme.border_subtle, 8.0, 1.0))
        .into()
}

fn table_cell_with_divider(
    cell: Element<'_, Message>,
    has_left_divider: bool,
    theme: PennaTheme,
) -> Element<'_, Message> {
    if !has_left_divider {
        return cell;
    }
    let divider = container(space().width(Length::Fixed(1.0)).height(Length::Fill))
        .style(move |_| panel_bg(theme.border_subtle));
    container(stack![cell, divider])
        .width(Length::FillPortion(1))
        .into()
}

fn map_column_alignment(align: ColumnAlign) -> Alignment {
    match align {
        ColumnAlign::None | ColumnAlign::Left => Alignment::Start,
        ColumnAlign::Center => Alignment::Center,
        ColumnAlign::Right => Alignment::End,
    }
}

fn render_inlines(
    inlines: &[InlineNode],
    size: f32,
    base_color: Color,
    theme: PennaTheme,
    bold: bool,
    fonts: ActiveFonts,
) -> Element<'_, Message> {
    render_inlines_aligned(
        inlines,
        size,
        base_color,
        theme,
        bold,
        ColumnAlign::None,
        fonts,
    )
}

fn render_inlines_aligned(
    inlines: &[InlineNode],
    size: f32,
    base_color: Color,
    theme: PennaTheme,
    bold: bool,
    align: ColumnAlign,
    fonts: ActiveFonts,
) -> Element<'_, Message> {
    let mut spans = Vec::new();
    collect_inline_spans(
        inlines, size, base_color, bold, false, false, theme, fonts, &mut spans,
    );
    let text_align = match align {
        ColumnAlign::None | ColumnAlign::Left => iced::alignment::Horizontal::Left,
        ColumnAlign::Center => iced::alignment::Horizontal::Center,
        ColumnAlign::Right => iced::alignment::Horizontal::Right,
    };
    rich_text::<String, Message, iced::Theme, iced::Renderer>(spans)
        .on_link_click(Message::OpenLink)
        .size(size)
        .line_height(1.7)
        .align_x(text_align)
        .font(if bold {
            fonts.sans_bold()
        } else {
            fonts.sans()
        })
        .into()
}

#[allow(clippy::too_many_arguments)]
fn collect_inline_spans<'a>(
    inlines: &'a [InlineNode],
    size: f32,
    color: Color,
    bold: bool,
    italic: bool,
    strikethrough: bool,
    theme: PennaTheme,
    fonts: ActiveFonts,
    out: &mut Vec<iced::widget::text::Span<'a, String, Font>>,
) {
    let font = Font {
        weight: if bold { Weight::Bold } else { Weight::Normal },
        style: if italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        },
        ..fonts.sans()
    };

    for node in inlines {
        match node {
            InlineNode::Text(s) => out.push(
                span(s.as_str())
                    .size(size)
                    .line_height(1.7)
                    .font(font)
                    .color(color)
                    .strikethrough(strikethrough),
            ),
            InlineNode::Code(code) => {
                let code_fg = if color == theme.text_muted {
                    theme.text_muted
                } else {
                    theme.fg_code_pill
                };
                out.push(pill_span(
                    code,
                    (size * 0.86).max(12.5),
                    code_fg,
                    theme.bg_code_pill,
                    Color::TRANSPARENT,
                    strikethrough,
                    fonts,
                ));
            }
            InlineNode::MathInline(latex) => out.push(pill_span(
                latex,
                (size * 0.90).max(12.5),
                theme.accent_primary,
                theme.bg_surface,
                theme.border_subtle,
                false,
                fonts,
            )),
            InlineNode::Strong(children) => collect_inline_spans(
                children,
                size,
                color,
                true,
                italic,
                strikethrough,
                theme,
                fonts,
                out,
            ),
            InlineNode::Emphasis(children) => {
                let emp = if color == theme.text_primary {
                    theme.text_emphasis()
                } else {
                    color
                };
                collect_inline_spans(
                    children,
                    size,
                    emp,
                    bold,
                    true,
                    strikethrough,
                    theme,
                    fonts,
                    out,
                );
            }
            InlineNode::Strikethrough(children) => collect_inline_spans(
                children,
                size,
                theme.text_muted,
                bold,
                italic,
                true,
                theme,
                fonts,
                out,
            ),
            InlineNode::Link { url, children, .. } => out.push(
                span(plain_text(children))
                    .size(size)
                    .line_height(1.7)
                    .font(font)
                    .color(theme.accent_primary)
                    .underline(true)
                    .link(url.clone()),
            ),
            InlineNode::Image { alt, url, .. } => {
                let label = if alt.is_empty() {
                    url.as_str()
                } else {
                    alt.as_str()
                };
                out.push(
                    span(format!("[Image: {label}]"))
                        .size(size * 0.9)
                        .font(fonts.mono())
                        .color(theme.text_secondary),
                );
            }
            InlineNode::FootnoteRef(label) => out.push(
                span(format_superscript(label))
                    .size((size * 0.82).max(11.0))
                    .font(fonts.sans())
                    .color(theme.text_muted),
            ),
            InlineNode::SoftBreak => out.push(span(" ").size(size).line_height(1.7).font(font)),
            InlineNode::HardBreak => out.push(span("\n").size(size).line_height(1.7).font(font)),
        }
    }
}

/// Builds a monospace pill span with non-breaking padding so adjacent prose never overlaps.
fn pill_span<'a>(
    text: &str,
    size: f32,
    fg: Color,
    bg: Color,
    border_color: Color,
    strikethrough: bool,
    fonts: ActiveFonts,
) -> iced::widget::text::Span<'a, String, Font> {
    let border_width = if border_color == Color::TRANSPARENT {
        0.0
    } else {
        1.0
    };
    span(format!("\u{00A0}{text}\u{00A0}"))
        .size(size)
        .line_height(1.7)
        .font(fonts.mono())
        .color(fg)
        .background(bg)
        .border(Border {
            color: border_color,
            width: border_width,
            radius: border::rounded(4.0).radius,
        })
        .padding([0.0, 0.0])
        .strikethrough(strikethrough)
}

fn format_superscript(label: &str) -> String {
    if !label.is_empty() && label.chars().all(|c| c.is_ascii_digit()) {
        label
            .chars()
            .map(|c| match c {
                '0' => '⁰',
                '1' => '¹',
                '2' => '²',
                '3' => '³',
                '4' => '⁴',
                '5' => '⁵',
                '6' => '⁶',
                '7' => '⁷',
                '8' => '⁸',
                '9' => '⁹',
                _ => c,
            })
            .collect()
    } else {
        format!("[{label}]")
    }
}

fn panel_bg(bg: Color) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(bg.into()),
        ..Default::default()
    }
}

fn rounded_bg(bg: Color, radius: f32) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(bg.into()),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: border::rounded(radius).radius,
        },
        ..Default::default()
    }
}

fn bordered_box(
    bg: Color,
    border_col: Color,
    radius: f32,
    width: f32,
) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(bg.into()),
        border: Border {
            color: border_col,
            width,
            radius: border::rounded(radius).radius,
        },
        ..Default::default()
    }
}

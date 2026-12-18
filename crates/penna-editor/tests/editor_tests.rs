use penna_core::parse_document;
use penna_editor::{
    EditorBuffer, ScrollSource, SearchOptions, Selection, SlashCommand, SyncGuard,
    editor_line_to_preview_target, find_matches, indent_lines, outdent_lines,
    preview_block_to_editor_line, replace_all_in_buffer, should_trigger_slash_menu, smart_enter,
    toggle_inline_wrap,
};

#[test]
fn korean_multibyte_cursor_and_ime_slash_guard() {
    let mut buf = EditorBuffer::from_text("안녕/");
    assert_eq!(buf.len_bytes(), 7);
    // Clamping mid-character byte offset must never panic
    buf.set_selection(Selection::collapsed(4));
    assert_eq!(buf.selection().head, 3);

    buf.set_selection(Selection::collapsed(7));
    buf.set_composing(true, Some(0..6));
    assert!(!should_trigger_slash_menu(&buf));

    buf.set_composing(false, None);
    // Preceded by Korean text (not whitespace or start of line) -> false
    assert!(!should_trigger_slash_menu(&buf));

    buf.insert_text("\n/");
    assert!(should_trigger_slash_menu(&buf));
    assert_eq!(SlashCommand::filter("mer"), vec![SlashCommand::Mermaid]);
    assert_eq!(SlashCommand::catalog().len(), 10);
}

#[test]
fn undo_redo_coalescing_and_surgical_toggle() -> Result<(), String> {
    let mut buf = EditorBuffer::from_text("- [ ] Task\r\n");
    buf.set_selection(Selection::collapsed(buf.len_bytes()));
    for ch in ["a", "b", "c"] {
        buf.insert_text(ch);
    }
    assert_eq!(buf.text(), "- [ ] Task\r\nabc");
    assert!(buf.undo());
    assert_eq!(buf.text(), "- [ ] Task\r\n");
    assert!(buf.redo());
    assert_eq!(buf.text(), "- [ ] Task\r\nabc");

    let checked = buf
        .toggle_checkbox_surgical(2..5)
        .map_err(|e| e.to_string())?;
    assert!(checked);
    assert_eq!(buf.text(), "- [x] Task\r\nabc");
    Ok(())
}

#[test]
fn smart_enter_indent_outdent_and_inline_wrap() {
    let mut buf = EditorBuffer::from_text("1. First item");
    buf.set_selection(Selection::collapsed(buf.len_bytes()));
    smart_enter(&mut buf);
    assert_eq!(buf.text(), "1. First item\n2. ");

    // Empty prefix line exits list
    smart_enter(&mut buf);
    assert_eq!(buf.text(), "1. First item\n");

    let mut todo = EditorBuffer::from_text("- [ ] Alpha");
    todo.set_selection(Selection::collapsed(todo.len_bytes()));
    smart_enter(&mut todo);
    assert_eq!(todo.text(), "- [ ] Alpha\n- [ ] ");

    indent_lines(&mut todo);
    assert_eq!(todo.text(), "- [ ] Alpha\n  - [ ] ");
    outdent_lines(&mut todo);
    assert_eq!(todo.text(), "- [ ] Alpha\n- [ ] ");

    let mut wrap = EditorBuffer::from_text("hello world");
    wrap.set_selection(Selection {
        anchor: 6,
        head: 11,
    });
    toggle_inline_wrap(&mut wrap, "**");
    assert_eq!(wrap.text(), "hello **world**");
    toggle_inline_wrap(&mut wrap, "**");
    assert_eq!(wrap.text(), "hello world");
}

#[test]
fn scroll_sync_and_search_replace_work_together() {
    let src = "# Heading\n\nFirst paragraph.\n\nSecond paragraph with Rust and rust.\n";
    let mut buf = EditorBuffer::from_text(src);
    let snap = buf.snapshot();
    let ir = parse_document(src);

    let target = editor_line_to_preview_target(&snap, &ir, 4);
    assert!(matches!(target, Some((2, _))));
    if let Some((blk_idx, ratio)) = target {
        let back_line = preview_block_to_editor_line(&snap, &ir, blk_idx, ratio);
        assert!(back_line.is_some());
    }

    let mut guard = SyncGuard::default();
    assert!(guard.should_apply(ScrollSource::Editor));
    assert!(!guard.should_apply(ScrollSource::Preview));
    guard.end_frame();
    assert!(guard.should_apply(ScrollSource::Preview));

    let hits = find_matches(
        src,
        "rust",
        SearchOptions {
            case_sensitive: false,
            whole_word: true,
        },
    );
    assert_eq!(hits.len(), 2);

    let replaced = replace_all_in_buffer(
        &mut buf,
        "rust",
        "Penna",
        SearchOptions {
            case_sensitive: false,
            whole_word: true,
        },
    );
    assert_eq!(replaced, 2);
    assert!(buf.text().contains("Penna and Penna."));
}

#[test]
fn table_helpers_format_add_row_and_add_column() {
    let raw = "| 이름 | 설명 |\n| :--- | :---: |\n| Penna | 순수 Rust |";
    let formatted = penna_editor::format_markdown_table(raw);
    assert!(formatted.is_some());

    let with_row = penna_editor::add_table_row(raw).unwrap_or_default();
    assert_eq!(with_row.lines().count(), 4);

    let with_col = penna_editor::add_table_column(raw).unwrap_or_default();
    assert!(with_col.contains("Col 3"));
}

use crate::buffer::{EditorBuffer, Selection};

/// Available `/` slash-command palette entries (`PRD-02` `F-02.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlashCommand {
    /// Insert H1 heading.
    H1,
    /// Insert H2 heading.
    H2,
    /// Insert H3 heading.
    H3,
    /// Insert task list item (`- [ ] `).
    Todo,
    /// Insert GitHub Alert (`> [!NOTE]`).
    Alert,
    /// Insert fenced code block.
    Code,
    /// Insert display math block (`$$ ... $$`).
    Math,
    /// Insert Mermaid flowchart snippet.
    Mermaid,
    /// Insert `3x3` GFM table.
    Table,
    /// Insert 4-backtick Carousel block.
    Carousel,
}

impl SlashCommand {
    /// Returns the full ordered catalog of slash commands.
    pub fn catalog() -> &'static [SlashCommand] {
        &[
            Self::H1,
            Self::H2,
            Self::H3,
            Self::Todo,
            Self::Alert,
            Self::Code,
            Self::Math,
            Self::Mermaid,
            Self::Table,
            Self::Carousel,
        ]
    }

    /// Returns the command trigger token (without leading `/`).
    pub fn keyword(self) -> &'static str {
        match self {
            Self::H1 => "h1",
            Self::H2 => "h2",
            Self::H3 => "h3",
            Self::Todo => "todo",
            Self::Alert => "alert",
            Self::Code => "code",
            Self::Math => "math",
            Self::Mermaid => "mermaid",
            Self::Table => "table",
            Self::Carousel => "carousel",
        }
    }

    /// Returns the Markdown template inserted by this command.
    pub fn snippet(self) -> &'static str {
        match self {
            Self::H1 => "# ",
            Self::H2 => "## ",
            Self::H3 => "### ",
            Self::Todo => "- [ ] ",
            Self::Alert => "> [!NOTE]\n> ",
            Self::Code => "```rust\n\n```\n",
            Self::Math => "$$\n\n$$\n",
            Self::Mermaid => "```mermaid\nflowchart TD\n    A --> B\n```\n",
            Self::Table => {
                "| Column 1 | Column 2 | Column 3 |\n| :--- | :--- | :--- |\n|  |  |  |\n|  |  |  |\n"
            }
            Self::Carousel => "````carousel\nSlide 1\n\n<!-- slide -->\n\nSlide 2\n````\n",
        }
    }

    /// Filters commands case-insensitively by prefix or substring on `query`.
    pub fn filter(query: &str) -> Vec<SlashCommand> {
        let q = query.trim().trim_start_matches('/').to_ascii_lowercase();
        if q.is_empty() {
            return Self::catalog().to_vec();
        }
        Self::catalog()
            .iter()
            .copied()
            .filter(|cmd| cmd.keyword().contains(&q))
            .collect()
    }
}

/// Returns `true` only when `/` was typed at a clean trigger position AND IME is NOT composing.
///
/// Strictly enforces the `PRD-03` Korean IME preedit guard (`is_composing == false`).
pub fn should_trigger_slash_menu(buffer: &EditorBuffer) -> bool {
    if buffer.ime_state().is_composing {
        return false;
    }
    let sel = buffer.selection();
    if !sel.is_empty() || sel.head == 0 {
        return false;
    }
    let line = buffer.byte_to_line(sel.head);
    let line_start = buffer.line_to_byte(line);
    let text = buffer.text();
    let Some(before_caret) = text.get(line_start..sel.head) else {
        return false;
    };
    let Some(without_slash) = before_caret.strip_suffix('/') else {
        return false;
    };
    without_slash.is_empty() || without_slash.ends_with(char::is_whitespace)
}

/// Executes smart `Enter` continuation for Markdown lists, task lists, and blockquotes (`F-02.3`).
pub fn smart_enter(buffer: &mut EditorBuffer) {
    let sel = buffer.selection();
    if !sel.is_empty() {
        buffer.insert_text("\n");
        return;
    }

    let line_idx = buffer.byte_to_line(sel.head);
    let line_start = buffer.line_to_byte(line_idx);
    let line_str = buffer.line_text(line_idx);
    let caret_in_line = sel.head.saturating_sub(line_start).min(line_str.len());

    // Only auto-continue when caret is at or past the prefix
    if let Some((prefix_len, next_prefix)) = detect_continuation(&line_str)
        && caret_in_line >= prefix_len
    {
        if line_str[prefix_len..].trim().is_empty() {
            // Empty list/quote item: terminate list by clearing the prefix
            let line_end = line_start + line_str.len();
            buffer.replace_range(line_start..line_end, "");
        } else {
            let insertion = format!("\n{next_prefix}");
            buffer.insert_text(&insertion);
        }
        return;
    }

    buffer.insert_text("\n");
}

fn detect_continuation(line: &str) -> Option<(usize, String)> {
    let indent_len = line.len() - line.trim_start_matches([' ', '\t']).len();
    let indent = &line[..indent_len];
    let rest = &line[indent_len..];

    for task_prefix in ["- [ ] ", "- [x] ", "- [X] "] {
        if rest.starts_with(task_prefix) {
            return Some((indent_len + task_prefix.len(), format!("{indent}- [ ] ")));
        }
    }
    for bullet in ["- ", "* ", "> "] {
        if rest.starts_with(bullet) {
            return Some((indent_len + bullet.len(), format!("{indent}{bullet}")));
        }
    }
    if let Some((num_str, after_dot)) = rest.split_once(". ")
        && !num_str.is_empty()
        && num_str.bytes().all(|b| b.is_ascii_digit())
        && let Ok(num) = num_str.parse::<u64>()
    {
        let _ = after_dot;
        let prefix_len = indent_len + num_str.len() + 2;
        return Some((prefix_len, format!("{indent}{}. ", num.saturating_add(1))));
    }
    None
}

/// Indents all lines intersecting the current selection by 2 spaces (`Tab`).
pub fn indent_lines(buffer: &mut EditorBuffer) {
    let sel_range = buffer.selection().range();
    let start_line = buffer.byte_to_line(sel_range.start);
    let end_line = buffer.byte_to_line(sel_range.end);

    for line in (start_line..=end_line).rev() {
        let pos = buffer.line_to_byte(line);
        buffer.replace_range(pos..pos, "  ");
    }
    let line_end = buffer.line_to_byte(end_line) + buffer.line_text(end_line).len();
    buffer.set_selection(Selection::collapsed(line_end));
}

/// Outdents all lines intersecting the current selection by up to 2 leading spaces (`Shift+Tab`).
pub fn outdent_lines(buffer: &mut EditorBuffer) {
    let sel_range = buffer.selection().range();
    let start_line = buffer.byte_to_line(sel_range.start);
    let end_line = buffer.byte_to_line(sel_range.end);

    for line in (start_line..=end_line).rev() {
        let text = buffer.line_text(line);
        let remove_len = if text.starts_with("  ") {
            2
        } else {
            usize::from(text.starts_with(' ') || text.starts_with('\t'))
        };
        if remove_len > 0 {
            let start = buffer.line_to_byte(line);
            buffer.delete_range(start..(start + remove_len));
        }
    }
}

/// Wraps or unwraps the current selection with an inline Markdown marker (`**`, `*`, `~~`, `` ` ``).
pub fn toggle_inline_wrap(buffer: &mut EditorBuffer, marker: &str) {
    if marker.is_empty() {
        return;
    }
    let sel_range = buffer.selection().range();
    let text = buffer.text();
    let m_len = marker.len();

    let Some(selected) = text.get(sel_range.clone()) else {
        return;
    };

    if selected.len() >= m_len * 2 && selected.starts_with(marker) && selected.ends_with(marker) {
        let inner = &selected[m_len..selected.len() - m_len];
        buffer.replace_range(sel_range.clone(), inner);
        buffer.set_selection(Selection {
            anchor: sel_range.start,
            head: sel_range.start + inner.len(),
        });
        return;
    }

    if sel_range.start >= m_len
        && sel_range.end + m_len <= text.len()
        && text.get((sel_range.start - m_len)..sel_range.start) == Some(marker)
        && text.get(sel_range.end..(sel_range.end + m_len)) == Some(marker)
    {
        let outer = (sel_range.start - m_len)..(sel_range.end + m_len);
        let inner = selected.to_string();
        buffer.replace_range(outer.clone(), &inner);
        buffer.set_selection(Selection {
            anchor: outer.start,
            head: outer.start + inner.len(),
        });
        return;
    }

    let wrapped = format!("{marker}{selected}{marker}");
    buffer.replace_range(sel_range.clone(), &wrapped);
    if sel_range.is_empty() {
        buffer.set_selection(Selection::collapsed(sel_range.start + m_len));
    } else {
        buffer.set_selection(Selection {
            anchor: sel_range.start,
            head: sel_range.start + wrapped.len(),
        });
    }
}

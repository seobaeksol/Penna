use std::ops::Range;

use penna_core::{CoreError, toggle_checkbox_edit};
use ropey::Rope;
use thiserror::Error;

use crate::history::{EditDelta, UndoHistory};

pub use crate::history::Selection;

/// Korean / CJK IME preedit tracking state (`PRD-03` Section 6).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImeState {
    /// `true` while an OS IME (e.g. Hangul 2-beolsik) is actively composing jamo.
    pub is_composing: bool,
    /// Optional byte span currently occupied by uncommitted preedit text.
    pub preedit_range: Option<Range<usize>>,
}

/// Errors returned by `penna-editor` buffer operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EditorError {
    /// Surgical checkbox edit failed in `penna-core`.
    #[error(transparent)]
    Core(#[from] CoreError),
}

/// `ropey::Rope`-backed Markdown text buffer with UTF-8 safe selection, Undo/Redo, and IME state.
#[derive(Debug, Clone)]
pub struct EditorBuffer {
    rope: Rope,
    selection: Selection,
    ime_state: ImeState,
    dirty: bool,
    history: UndoHistory,
}

impl Default for EditorBuffer {
    fn default() -> Self {
        Self::from_text("")
    }
}

impl From<&str> for EditorBuffer {
    fn from(text: &str) -> Self {
        Self::from_text(text)
    }
}

impl EditorBuffer {
    /// Creates a clean buffer initialized with `text`.
    pub fn from_text(text: &str) -> Self {
        Self {
            rope: Rope::from_str(text),
            selection: Selection::collapsed(0),
            ime_state: ImeState::default(),
            dirty: false,
            history: UndoHistory::default(),
        }
    }

    /// Replaces the entire buffer (e.g. on external auto-reload), clearing dirty and undo history.
    pub fn reset_from_str(&mut self, text: &str) {
        self.rope = Rope::from_str(text);
        let clamped = self.clamp_to_char_boundary(self.selection.head);
        self.selection = Selection::collapsed(clamped);
        self.ime_state = ImeState::default();
        self.dirty = false;
        self.history.clear();
    }

    /// Returns an `O(1)` copy-on-write `Rope` snapshot for background parsing (`TECH-02` 6.4).
    pub fn snapshot(&self) -> Rope {
        self.rope.clone()
    }

    /// Materializes the full buffer contents as a `String`.
    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    /// Total UTF-8 byte length of the buffer.
    pub fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
    }

    /// Total number of lines in the buffer.
    pub fn len_lines(&self) -> usize {
        self.rope.len_lines()
    }

    /// `true` if there are unsaved edits.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Marks the buffer clean after saving to disk.
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    /// Returns current selection.
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Updates selection, clamping both anchor and head safely to UTF-8 char boundaries.
    pub fn set_selection(&mut self, sel: Selection) {
        self.selection = Selection {
            anchor: self.clamp_to_char_boundary(sel.anchor),
            head: self.clamp_to_char_boundary(sel.head),
        };
    }

    /// Returns active IME composition state.
    pub fn ime_state(&self) -> &ImeState {
        &self.ime_state
    }

    /// Updates IME preedit composition state.
    pub fn set_composing(&mut self, is_composing: bool, preedit_range: Option<Range<usize>>) {
        let clamped = preedit_range.map(|r| {
            let s = self.clamp_to_char_boundary(r.start);
            let e = self.clamp_to_char_boundary(r.end).max(s);
            s..e
        });
        self.ime_state = ImeState {
            is_composing,
            preedit_range: if is_composing { clamped } else { None },
        };
    }

    /// Clamps `byte_offset` to `[0..=len_bytes]` on a valid UTF-8 character boundary.
    pub fn clamp_to_char_boundary(&self, byte_offset: usize) -> usize {
        let clamped = byte_offset.min(self.rope.len_bytes());
        let char_idx = self.rope.byte_to_char(clamped);
        let boundary = self.rope.char_to_byte(char_idx);
        if boundary <= clamped {
            boundary
        } else {
            self.rope.char_to_byte(char_idx.saturating_sub(1))
        }
    }

    /// Converts a zero-based line index to its starting byte offset.
    pub fn line_to_byte(&self, line_idx: usize) -> usize {
        let safe_line = line_idx.min(self.rope.len_lines().saturating_sub(1));
        self.rope.line_to_byte(safe_line)
    }

    /// Converts a byte offset to its zero-based line index.
    pub fn byte_to_line(&self, byte_offset: usize) -> usize {
        let clamped = self.clamp_to_char_boundary(byte_offset);
        self.rope.byte_to_line(clamped)
    }

    /// Returns 1-based `(line, column_chars)` for Status Bar display (`Ln X, Col Y`).
    pub fn line_col(&self, byte_offset: usize) -> (usize, usize) {
        let clamped = self.clamp_to_char_boundary(byte_offset);
        let line = self.rope.byte_to_line(clamped);
        let line_start_char = self.rope.line_to_char(line);
        let head_char = self.rope.byte_to_char(clamped);
        (line + 1, head_char.saturating_sub(line_start_char) + 1)
    }

    /// Returns the text of zero-based `line_idx` without trailing newline characters.
    pub fn line_text(&self, line_idx: usize) -> String {
        if line_idx >= self.rope.len_lines() {
            return String::new();
        }
        let s = self.rope.line(line_idx).to_string();
        s.trim_end_matches(['\r', '\n']).to_string()
    }

    /// Counts whitespace-delimited words in the buffer.
    pub fn word_count(&self) -> usize {
        self.rope
            .chunks()
            .fold((0usize, false), |(count, in_word), chunk| {
                let mut c = count;
                let mut w = in_word;
                for ch in chunk.chars() {
                    if ch.is_whitespace() {
                        w = false;
                    } else if !w {
                        c += 1;
                        w = true;
                    }
                }
                (c, w)
            })
            .0
    }

    /// Inserts `text` at the current selection (replacing any selected range).
    pub fn insert_text(&mut self, text: &str) {
        let range = self.selection.range();
        let coalescible = text.chars().count() == 1;
        self.apply_edit(range, text, coalescible);
    }

    /// Deletes the current selection, or the character immediately preceding the caret.
    pub fn backspace(&mut self) {
        if !self.selection.is_empty() {
            self.apply_edit(self.selection.range(), "", false);
            return;
        }
        let head = self.selection.head;
        if head == 0 {
            return;
        }
        let head_char = self.rope.byte_to_char(head);
        let prev_byte = self.rope.char_to_byte(head_char.saturating_sub(1));
        self.apply_edit(prev_byte..head, "", false);
    }

    /// Deletes `range` (clamped to char boundaries) and collapses caret at `range.start`.
    pub fn delete_range(&mut self, range: Range<usize>) {
        self.apply_edit(range, "", false);
    }

    /// Replaces `range` with `replacement` and records an undo transaction.
    pub fn replace_range(&mut self, range: Range<usize>, replacement: &str) {
        self.apply_edit(range, replacement, false);
    }

    /// Performs a surgical 3-byte checkbox toggle (`[ ]` <-> `[x]`) preserving formatting & CRLF.
    pub fn toggle_checkbox_surgical(&mut self, span: Range<usize>) -> Result<bool, EditorError> {
        let current = self.text();
        let edit = toggle_checkbox_edit(&current, span)?;
        self.apply_edit(edit.span, edit.replacement, false);
        Ok(edit.new_checked)
    }

    /// Undoes the most recent edit transaction, returning `true` if applied.
    pub fn undo(&mut self) -> bool {
        let Some(delta) = self.history.pop_undo() else {
            return false;
        };
        let del_start_char = self.rope.byte_to_char(delta.start);
        let del_end_char = self.rope.byte_to_char(delta.start + delta.new_text.len());
        self.rope.remove(del_start_char..del_end_char);
        self.rope.insert(del_start_char, &delta.old_text);
        self.selection = delta.before_sel;
        self.dirty = true;
        true
    }

    /// Redoes the most recently undone edit transaction, returning `true` if applied.
    pub fn redo(&mut self) -> bool {
        let Some(delta) = self.history.pop_redo() else {
            return false;
        };
        let del_start_char = self.rope.byte_to_char(delta.start);
        let del_end_char = self.rope.byte_to_char(delta.start + delta.old_text.len());
        self.rope.remove(del_start_char..del_end_char);
        self.rope.insert(del_start_char, &delta.new_text);
        self.selection = delta.after_sel;
        self.dirty = true;
        true
    }

    fn apply_edit(&mut self, range: Range<usize>, replacement: &str, coalescible: bool) {
        let start = self.clamp_to_char_boundary(range.start);
        let end = self.clamp_to_char_boundary(range.end).max(start);

        let before_sel = self.selection;
        let start_char = self.rope.byte_to_char(start);
        let end_char = self.rope.byte_to_char(end);
        let old_text = self.rope.slice(start_char..end_char).to_string();

        self.rope.remove(start_char..end_char);
        self.rope.insert(start_char, replacement);

        let new_caret = start + replacement.len();
        let after_sel = Selection::collapsed(new_caret);
        self.selection = after_sel;
        self.dirty = true;

        self.history.push(EditDelta {
            start,
            old_text,
            new_text: replacement.to_string(),
            before_sel,
            after_sel,
            coalescible,
        });
    }
}

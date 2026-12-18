use std::ops::Range;

/// Current cursor/selection in UTF-8 byte offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Selection {
    /// Byte offset where selection started.
    pub anchor: usize,
    /// Byte offset of active caret head.
    pub head: usize,
}

impl Selection {
    /// Creates a collapsed caret selection at `offset`.
    pub fn collapsed(offset: usize) -> Self {
        Self {
            anchor: offset,
            head: offset,
        }
    }

    /// Returns normalized `(start..end)` byte range.
    pub fn range(self) -> Range<usize> {
        if self.anchor <= self.head {
            self.anchor..self.head
        } else {
            self.head..self.anchor
        }
    }

    /// Returns `true` when `anchor == head`.
    pub fn is_empty(self) -> bool {
        self.anchor == self.head
    }
}

/// Reversible single-buffer edit delta (`PRD-02` `F-02.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EditDelta {
    pub(crate) start: usize,
    pub(crate) old_text: String,
    pub(crate) new_text: String,
    pub(crate) before_sel: Selection,
    pub(crate) after_sel: Selection,
    pub(crate) coalescible: bool,
}

/// Undo/Redo transaction stack with adjacent typing coalescing.
#[derive(Debug, Default, Clone)]
pub(crate) struct UndoHistory {
    undo_stack: Vec<EditDelta>,
    redo_stack: Vec<EditDelta>,
}

impl UndoHistory {
    pub(crate) fn push(&mut self, delta: EditDelta) {
        self.redo_stack.clear();

        if delta.coalescible
            && let Some(prev) = self.undo_stack.last_mut()
            && prev.coalescible
            && prev.old_text.is_empty()
            && delta.old_text.is_empty()
            && prev.start + prev.new_text.len() == delta.start
            && !is_word_break(&delta.new_text)
        {
            prev.new_text.push_str(&delta.new_text);
            prev.after_sel = delta.after_sel;
            return;
        }

        self.undo_stack.push(delta);
    }

    pub(crate) fn pop_undo(&mut self) -> Option<EditDelta> {
        let delta = self.undo_stack.pop()?;
        self.redo_stack.push(delta.clone());
        Some(delta)
    }

    pub(crate) fn pop_redo(&mut self) -> Option<EditDelta> {
        let delta = self.redo_stack.pop()?;
        self.undo_stack.push(delta.clone());
        Some(delta)
    }

    pub(crate) fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

fn is_word_break(s: &str) -> bool {
    s.chars().any(|c| c.is_whitespace() || c == '\n')
}

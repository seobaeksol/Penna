use penna_core::{DocumentIr, find_block_for_byte};
use ropey::Rope;

/// Origin of a scroll sync update to prevent bidirectional feedback loops (`TECH-02` 5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollSource {
    /// Scroll originated in the source code editor pane.
    Editor,
    /// Scroll originated in the rendered preview pane.
    Preview,
}

/// 1-frame reflection guard preventing infinite editor <-> preview scroll loops.
#[derive(Debug, Default, Clone, Copy)]
pub struct SyncGuard {
    active_source: Option<ScrollSource>,
}

impl SyncGuard {
    /// Begins a scroll sync pass from `source`; returns `false` if suppressed by an active reflection.
    pub fn should_apply(&mut self, incoming: ScrollSource) -> bool {
        if let Some(active) = self.active_source
            && active != incoming
        {
            return false;
        }
        self.active_source = Some(incoming);
        true
    }

    /// Clears the guard at the end of the current UI frame.
    pub fn end_frame(&mut self) {
        self.active_source = None;
    }
}

/// Maps top visible editor line (`0`-based) to `(preview_block_index, progress_ratio)`.
pub fn editor_line_to_preview_target(
    rope: &Rope,
    doc: &DocumentIr,
    top_line: usize,
) -> Option<(usize, f32)> {
    if doc.blocks.is_empty() || rope.len_lines() == 0 {
        return None;
    }
    let safe_line = top_line.min(rope.len_lines().saturating_sub(1));
    let byte_offset = rope.line_to_byte(safe_line);
    find_block_for_byte(&doc.blocks, byte_offset)
}

/// Maps a preview block index and intra-block scroll progress (`0.0..=1.0`) to an editor line.
pub fn preview_block_to_editor_line(
    rope: &Rope,
    doc: &DocumentIr,
    block_idx: usize,
    progress: f32,
) -> Option<usize> {
    let block = doc.blocks.get(block_idx)?;
    let span = &block.source_span;
    let clamped_ratio = progress.clamp(0.0, 1.0);
    let len = span.end.saturating_sub(span.start) as f32;
    let raw_byte = span.start + (len * clamped_ratio).round() as usize;
    let safe_byte = raw_byte.min(rope.len_bytes());
    Some(rope.byte_to_line(safe_byte))
}

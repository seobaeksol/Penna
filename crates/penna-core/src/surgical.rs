use std::ops::Range;

use crate::error::CoreError;

/// Result of a surgical 3-byte checkbox toggle (`TECH-02` Section 5.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurgicalEdit {
    /// Exact 3-byte `[ ]` or `[x]` range in the source text.
    pub span: Range<usize>,
    /// Replacement 3-byte slice (`"[x]"` or `"[ ]"`).
    pub replacement: &'static str,
    /// Resulting checkbox checked state after applying the edit.
    pub new_checked: bool,
}

/// Computes a surgical 3-byte checkbox replacement without modifying any surrounding bytes.
pub fn toggle_checkbox_edit(source: &str, span: Range<usize>) -> Result<SurgicalEdit, CoreError> {
    let doc_len = source.len();
    if span.start > span.end || span.end > doc_len || span.len() != 3 {
        return Err(CoreError::InvalidCheckboxSpan { span, doc_len });
    }
    if !source.is_char_boundary(span.start) {
        return Err(CoreError::NonCharBoundary { offset: span.start });
    }
    if !source.is_char_boundary(span.end) {
        return Err(CoreError::NonCharBoundary { offset: span.end });
    }

    let current = &source[span.clone()];
    let (replacement, new_checked) = match current {
        "[ ]" => ("[x]", true),
        "[x]" | "[X]" => ("[ ]", false),
        other => {
            return Err(CoreError::UnexpectedCheckboxSlice {
                span,
                found: other.to_string(),
            });
        }
    };

    Ok(SurgicalEdit {
        span,
        replacement,
        new_checked,
    })
}

/// Applies a surgical 3-byte checkbox toggle directly in `source`, preserving whitespace and CRLF/LF.
pub fn toggle_checkbox_in_place(
    source: &mut String,
    span: Range<usize>,
) -> Result<bool, CoreError> {
    let edit = toggle_checkbox_edit(source, span)?;
    source.replace_range(edit.span, edit.replacement);
    Ok(edit.new_checked)
}

#[cfg(test)]
mod tests {
    use super::toggle_checkbox_in_place;

    #[test]
    fn preserves_crlf_and_indentation_byte_for_byte() {
        let original = "# Todo\r\n  - [ ] First task\r\n  - [x] Second task\r\n";
        let mut doc = original.to_string();
        let first_idx = doc.find("[ ]").unwrap_or(0);
        let span = first_idx..(first_idx + 3);

        let checked = toggle_checkbox_in_place(&mut doc, span.clone());
        assert_eq!(checked, Ok(true));
        assert_eq!(
            doc,
            "# Todo\r\n  - [x] First task\r\n  - [x] Second task\r\n"
        );

        let unchecked = toggle_checkbox_in_place(&mut doc, span);
        assert_eq!(unchecked, Ok(false));
        assert_eq!(doc, original);
    }
}

use std::ops::Range;
use thiserror::Error;

/// Errors produced by `penna-core` domain operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CoreError {
    /// Provided byte span is out of bounds or inverted for the document.
    #[error("invalid checkbox span {span:?} for document of {doc_len} bytes")]
    InvalidCheckboxSpan {
        /// Requested byte span.
        span: Range<usize>,
        /// Total UTF-8 byte length of the document.
        doc_len: usize,
    },

    /// Provided byte offset does not fall on a UTF-8 character boundary.
    #[error("byte offset {offset} is not on a UTF-8 character boundary")]
    NonCharBoundary {
        /// Invalid byte offset.
        offset: usize,
    },

    /// Target 3-byte slice is not a recognized Markdown task-list checkbox.
    #[error("expected `[ ]` or `[x]` at {span:?}, found `{found}`")]
    UnexpectedCheckboxSlice {
        /// Target byte span.
        span: Range<usize>,
        /// Actual slice contents found at `span`.
        found: String,
    },
}

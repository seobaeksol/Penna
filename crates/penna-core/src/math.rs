/// Checks if a raw paragraph slice is a bracketed display math block (`\[ ... \]`).
pub(crate) fn try_extract_bracket_math_block(raw_para: &str) -> Option<String> {
    let trimmed = raw_para.trim();
    let inner = trimmed.strip_prefix(r"\[")?.strip_suffix(r"\]")?;
    let latex = inner.trim();
    if latex.is_empty() {
        None
    } else {
        Some(latex.to_string())
    }
}

/// Validates whether a `pulldown-cmark` `InlineMath` node is genuine math
/// rather than a currency false positive (e.g. `$100 ... $200` or `$ 200`).
pub(crate) fn is_valid_inline_math(latex: &str, trailing_source: &str) -> bool {
    if latex.is_empty()
        || latex.starts_with(char::is_whitespace)
        || latex.ends_with(char::is_whitespace)
    {
        return false;
    }
    if trailing_source.starts_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    true
}

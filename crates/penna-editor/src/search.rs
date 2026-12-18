use std::ops::Range;

use crate::buffer::EditorBuffer;

/// Options controlling document search and replace (`PRD-02` `F-03.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchOptions {
    /// Match exact letter case when `true`.
    pub case_sensitive: bool,
    /// Require word boundaries around the match when `true`.
    pub whole_word: bool,
}

/// Single search match inside a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    /// UTF-8 byte range in the source document.
    pub range: Range<usize>,
    /// 1-based line number where the match begins.
    pub line: usize,
}

/// Finds all non-overlapping occurrences of `query` in `text`.
pub fn find_matches(text: &str, query: &str, opts: SearchOptions) -> Vec<SearchMatch> {
    if query.is_empty() {
        return Vec::new();
    }

    let mut matches = Vec::new();
    if opts.case_sensitive {
        collect_exact_matches(text, text, query, opts.whole_word, &mut matches);
    } else {
        let lower_text = text.to_lowercase();
        let lower_query = query.to_lowercase();
        // Only perform direct byte mapping when lowercasing preserves UTF-8 byte offsets.
        if lower_text.len() == text.len() {
            collect_exact_matches(
                text,
                &lower_text,
                &lower_query,
                opts.whole_word,
                &mut matches,
            );
        } else {
            collect_char_case_insensitive_matches(text, query, opts.whole_word, &mut matches);
        }
    }
    matches
}

fn collect_exact_matches(
    original: &str,
    haystack: &str,
    needle: &str,
    whole_word: bool,
    out: &mut Vec<SearchMatch>,
) {
    let mut offset = 0usize;
    while let Some(rel) = haystack[offset..].find(needle) {
        let start = offset + rel;
        let end = start + needle.len();
        if (!whole_word || is_whole_word(original, start, end))
            && original.is_char_boundary(start)
            && original.is_char_boundary(end)
        {
            let line = original[..start].bytes().filter(|&b| b == b'\n').count() + 1;
            out.push(SearchMatch {
                range: start..end,
                line,
            });
        }
        offset = end;
    }
}

fn collect_char_case_insensitive_matches(
    original: &str,
    query: &str,
    whole_word: bool,
    out: &mut Vec<SearchMatch>,
) {
    let query_lower: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if query_lower.is_empty() {
        return;
    }
    let indices: Vec<(usize, char)> = original.char_indices().collect();
    let mut i = 0usize;
    while i < indices.len() {
        let start = indices[i].0;
        let mut q_idx = 0usize;
        let mut j = i;
        let mut matched_end = None;
        while j < indices.len() && q_idx < query_lower.len() {
            let mut ch_lower = indices[j].1.to_lowercase();
            let mut ok = true;
            for lc in ch_lower.by_ref() {
                if query_lower.get(q_idx) != Some(&lc) {
                    ok = false;
                    break;
                }
                q_idx += 1;
            }
            if !ok {
                break;
            }
            j += 1;
            if q_idx == query_lower.len() {
                let end = indices.get(j).map_or(original.len(), |&(b, _)| b);
                matched_end = Some((end, j));
                break;
            }
        }
        if let Some((end, next_i)) = matched_end {
            if !whole_word || is_whole_word(original, start, end) {
                let line = original[..start].bytes().filter(|&b| b == b'\n').count() + 1;
                out.push(SearchMatch {
                    range: start..end,
                    line,
                });
            }
            i = next_i;
        } else {
            i += 1;
        }
    }
}

fn is_whole_word(text: &str, start: usize, end: usize) -> bool {
    let left_ok = text[..start]
        .chars()
        .next_back()
        .is_none_or(|c| !is_word_char(c));
    let right_ok = text[end..].chars().next().is_none_or(|c| !is_word_char(c));
    left_ok && right_ok
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Replaces all matches in `buffer` in reverse order, returning the number of replacements.
pub fn replace_all_in_buffer(
    buffer: &mut EditorBuffer,
    query: &str,
    replacement: &str,
    opts: SearchOptions,
) -> usize {
    let text = buffer.text();
    let matches = find_matches(&text, query, opts);
    let count = matches.len();
    for m in matches.into_iter().rev() {
        buffer.replace_range(m.range, replacement);
    }
    count
}

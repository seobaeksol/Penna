use crate::ir::Frontmatter;

/// Extracts leading YAML frontmatter (`--- ... ---`) at byte offset `0`,
/// returning `(Some(Frontmatter), body_start_offset)` or `(None, 0)`.
pub(crate) fn parse_frontmatter(source: &str) -> (Option<Frontmatter>, usize) {
    let Some(after_open) = strip_opening_fence(source) else {
        return (None, 0);
    };

    let open_len = source.len() - after_open.len();
    let mut cursor = 0usize;

    for line in after_open.split_inclusive('\n') {
        let trimmed_line = line.trim_end_matches(['\r', '\n']);
        if trimmed_line == "---" {
            let raw_end = open_len + cursor;
            let raw = source[open_len..raw_end]
                .trim_end_matches(['\r', '\n'])
                .to_string();
            let total_end = raw_end + line.len();
            let entries = parse_yaml_entries(&raw);
            return (
                Some(Frontmatter {
                    raw,
                    entries,
                    source_span: 0..total_end,
                }),
                total_end,
            );
        }
        cursor += line.len();
    }

    (None, 0)
}

fn strip_opening_fence(source: &str) -> Option<&str> {
    if let Some(rest) = source.strip_prefix("---\r\n") {
        Some(rest)
    } else if let Some(rest) = source.strip_prefix("---\n") {
        Some(rest)
    } else {
        None
    }
}

fn parse_yaml_entries(raw: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let cleaned_val = strip_matching_quotes(value.trim()).to_string();
        entries.push((key.to_string(), cleaned_val));
    }
    entries
}

fn strip_matching_quotes(val: &str) -> &str {
    if val.len() >= 2
        && ((val.starts_with('"') && val.ends_with('"'))
            || (val.starts_with('\'') && val.ends_with('\'')))
    {
        &val[1..val.len() - 1]
    } else {
        val
    }
}

#[cfg(test)]
mod tests {
    use super::parse_frontmatter;

    #[test]
    fn parses_lf_and_crlf_frontmatter() {
        let lf = "---\ntitle: \"Penna\"\ntags: [rust, md]\n---\n# Heading\n";
        let (fm, offset) = parse_frontmatter(lf);
        assert!(fm.is_some());
        if let Some(fm) = fm {
            assert_eq!(fm.source_span, 0..offset);
            assert_eq!(fm.entries[0], ("title".to_string(), "Penna".to_string()));
        }
        assert_eq!(&lf[offset..], "# Heading\n");

        let crlf = "---\r\ntitle: 'Test'\r\n---\r\nBody";
        let (fm2, offset2) = parse_frontmatter(crlf);
        assert!(fm2.is_some());
        assert_eq!(&crlf[offset2..], "Body");
    }

    #[test]
    fn ignores_thematic_break_without_closing_fence() {
        let src = "---\n\n# Heading\n";
        let (fm, offset) = parse_frontmatter(src);
        assert!(fm.is_none());
        assert_eq!(offset, 0);
    }
}

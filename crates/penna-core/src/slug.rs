use std::collections::HashMap;

/// Stateful GitHub-style heading slug generator with deduplication.
#[derive(Debug, Default)]
pub(crate) struct Slugger {
    counts: HashMap<String, usize>,
}

impl Slugger {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Generates a unique slug from plain heading text (preserving Korean Hangul and ASCII).
    pub(crate) fn next_slug(&mut self, title: &str) -> String {
        let base = slugify(title);
        let count = self.counts.entry(base.clone()).or_insert(0);
        let result = if *count == 0 {
            base
        } else {
            format!("{base}-{count}")
        };
        *count += 1;
        result
    }
}

pub(crate) fn slugify(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let mut prev_hyphen = true;

    for ch in title.chars() {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            prev_hyphen = false;
        } else if (ch.is_whitespace() || ch == '-' || ch == '_') && !prev_hyphen {
            out.push('-');
            prev_hyphen = true;
        }
    }

    while out.ends_with('-') {
        out.pop();
    }

    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Slugger;

    #[test]
    fn generates_unique_slugs_with_korean_text() {
        let mut slugger = Slugger::new();
        assert_eq!(slugger.next_slug("Penna 시작하기"), "penna-시작하기");
        assert_eq!(slugger.next_slug("Penna 시작하기"), "penna-시작하기-1");
        assert_eq!(
            slugger.next_slug("1. GitHub Alerts (5종)"),
            "1-github-alerts-5종"
        );
    }
}

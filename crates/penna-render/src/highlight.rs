use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

use crate::types::{HighlightedLine, RgbaColor, StyledSpan, ThemeMode};

/// Swappable syntax highlighter abstraction (`ADR-04`).
pub trait SyntaxHighlighter: Send + Sync {
    /// Highlights `code` for an optional `language` tag under `theme`.
    fn highlight(
        &self,
        language: Option<&str>,
        code: &str,
        theme: ThemeMode,
    ) -> Vec<HighlightedLine>;
}

/// Default pure-Rust `syntect` syntax highlighter (`fancy-regex` backend, zero C deps).
#[derive(Debug)]
pub struct SyntectHighlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
}

impl Default for SyntectHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl SyntectHighlighter {
    /// Loads default `TextMate` syntax definitions and built-in themes.
    pub fn new() -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
        }
    }

    fn fallback_fg(theme: ThemeMode) -> RgbaColor {
        match theme {
            ThemeMode::Light => RgbaColor {
                r: 0x1F,
                g: 0x23,
                b: 0x28,
                a: 0xFF,
            },
            ThemeMode::Dark => RgbaColor {
                r: 0xE6,
                g: 0xED,
                b: 0xF3,
                a: 0xFF,
            },
        }
    }
}

impl SyntaxHighlighter for SyntectHighlighter {
    fn highlight(
        &self,
        language: Option<&str>,
        code: &str,
        theme: ThemeMode,
    ) -> Vec<HighlightedLine> {
        let theme_name = match theme {
            ThemeMode::Light => "InspiredGitHub",
            ThemeMode::Dark => "base16-eighties.dark",
        };

        let syntax = language
            .and_then(|lang| {
                self.syntax_set
                    .find_syntax_by_token(lang)
                    .or_else(|| self.syntax_set.find_syntax_by_name(lang))
                    .or_else(|| {
                        let mapped = match lang.to_ascii_lowercase().as_str() {
                            "toml" => Some("ini"),
                            "powershell" | "ps1" | "pwsh" => Some("sh"),
                            "ts" | "tsx" | "typescript" | "jsx" => Some("js"),
                            _ => None,
                        }?;
                        self.syntax_set.find_syntax_by_token(mapped)
                    })
            })
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let Some(selected_theme) = self.theme_set.themes.get(theme_name) else {
            return plain_lines(code, Self::fallback_fg(theme));
        };

        let mut highlighter = HighlightLines::new(syntax, selected_theme);
        let mut out = Vec::new();

        for line in LinesWithEndings::from(code) {
            let trimmed = line.trim_end_matches(['\r', '\n']);
            match highlighter.highlight_line(trimmed, &self.syntax_set) {
                Ok(ranges) => {
                    let spans = ranges
                        .into_iter()
                        .filter(|(_, s)| !s.is_empty())
                        .map(|(style, s)| StyledSpan {
                            text: s.to_string(),
                            fg: RgbaColor {
                                r: style.foreground.r,
                                g: style.foreground.g,
                                b: style.foreground.b,
                                a: style.foreground.a,
                            },
                            bold: style.font_style.contains(FontStyle::BOLD),
                            italic: style.font_style.contains(FontStyle::ITALIC),
                        })
                        .collect();
                    out.push(HighlightedLine { spans });
                }
                Err(_) => {
                    out.push(HighlightedLine {
                        spans: vec![StyledSpan {
                            text: trimmed.to_string(),
                            fg: Self::fallback_fg(theme),
                            bold: false,
                            italic: false,
                        }],
                    });
                }
            }
        }

        if code.is_empty() {
            out.push(HighlightedLine { spans: Vec::new() });
        }

        out
    }
}

fn plain_lines(code: &str, fg: RgbaColor) -> Vec<HighlightedLine> {
    code.lines()
        .map(|line| HighlightedLine {
            spans: vec![StyledSpan {
                text: line.to_string(),
                fg,
                bold: false,
                italic: false,
            }],
        })
        .collect()
}

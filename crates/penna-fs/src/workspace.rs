use std::fs;
use std::path::{Path, PathBuf};

use crate::error::FsError;

const MAX_SCAN_ENTRIES: usize = 2_000;
const MAX_SCAN_DEPTH: usize = 8;

/// A Markdown file or directory entry discovered inside a workspace folder (`PRD-02` `F-03.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceEntry {
    /// Absolute or workspace-relative filesystem path.
    pub path: PathBuf,
    /// Forward-slash relative path from the workspace root.
    pub rel_path: String,
    /// `true` for directories containing Markdown files, `false` for `.md`/`.markdown` files.
    pub is_dir: bool,
    /// Nesting depth relative to `root` (`0` for direct children).
    pub depth: usize,
}

/// Recursively scans `root` for `.md`/`.markdown` files and their parent directories.
///
/// Skips `.git`, `target`, `node_modules`, `.vscode`, `.idea`, and dot-prefixed hidden folders.
pub fn scan_workspace_markdown(root: &Path) -> Result<Vec<WorkspaceEntry>, FsError> {
    if !root.is_dir() {
        return Err(FsError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("workspace directory not found: {}", root.display()),
        )));
    }
    let mut out = Vec::new();
    scan_dir(root, root, 0, &mut out);
    Ok(out)
}

fn scan_dir(root: &Path, dir: &Path, depth: usize, out: &mut Vec<WorkspaceEntry>) -> bool {
    if depth > MAX_SCAN_DEPTH || out.len() >= MAX_SCAN_ENTRIES {
        return false;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };

    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if should_skip_name(name) {
            continue;
        }
        if path.is_dir() {
            dirs.push((name.to_ascii_lowercase(), path));
        } else if is_markdown_file(&path) {
            files.push((name.to_ascii_lowercase(), path));
        }
    }

    dirs.sort_by(|a, b| a.0.cmp(&b.0));
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut has_markdown = !files.is_empty();

    for (_, sub_dir) in dirs {
        if out.len() >= MAX_SCAN_ENTRIES {
            break;
        }
        let insert_idx = out.len();
        let sub_has_md = scan_dir(root, &sub_dir, depth + 1, out);
        if sub_has_md {
            has_markdown = true;
            let rel_path = relative_slash_path(root, &sub_dir);
            out.insert(
                insert_idx,
                WorkspaceEntry {
                    path: sub_dir,
                    rel_path,
                    is_dir: true,
                    depth,
                },
            );
        }
    }

    for (_, file_path) in files {
        if out.len() >= MAX_SCAN_ENTRIES {
            break;
        }
        let rel_path = relative_slash_path(root, &file_path);
        out.push(WorkspaceEntry {
            path: file_path,
            rel_path,
            is_dir: false,
            depth,
        });
    }

    has_markdown
}

fn should_skip_name(name: &str) -> bool {
    name.starts_with('.') || matches!(name, "target" | "node_modules" | "dist")
}

fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown"))
}

fn relative_slash_path(root: &Path, target: &Path) -> String {
    let rel = target.strip_prefix(root).unwrap_or(target);
    rel.to_string_lossy().replace('\\', "/")
}

/// Scores `candidate` against `query` using case-insensitive subsequence fuzzy matching.
///
/// Rewards consecutive character runs and matches right after `/`, `\`, `-`, or `_`.
pub fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    let q_trimmed = query.trim();
    if q_trimmed.is_empty() {
        return Some(0);
    }

    let q_chars: Vec<char> = q_trimmed.chars().flat_map(char::to_lowercase).collect();
    let c_chars: Vec<char> = candidate.chars().flat_map(char::to_lowercase).collect();

    let mut q_idx = 0usize;
    let mut score = 0i32;
    let mut prev_match_idx: Option<usize> = None;

    for (c_idx, &ch) in c_chars.iter().enumerate() {
        if q_idx < q_chars.len() && ch == q_chars[q_idx] {
            let mut bonus = 10;
            if prev_match_idx.is_some_and(|p| p + 1 == c_idx) {
                bonus += 15;
            }
            if c_idx == 0
                || c_chars
                    .get(c_idx.saturating_sub(1))
                    .is_some_and(|prev| matches!(prev, '/' | '\\' | '-' | '_' | '.'))
            {
                bonus += 12;
            }
            score += bonus;
            prev_match_idx = Some(c_idx);
            q_idx += 1;
        }
    }

    if q_idx == q_chars.len() {
        let len_penalty = i32::try_from(c_chars.len()).unwrap_or(i32::MAX) / 4;
        Some(score - len_penalty)
    } else {
        None
    }
}

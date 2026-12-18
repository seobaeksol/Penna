/// Parses a GFM pipe table, pads columns cleanly, and preserves column alignment markers.
pub fn format_markdown_table(table_md: &str) -> Option<String> {
    let mut parsed = parse_pipe_table(table_md)?;
    normalize_table(&mut parsed);
    Some(serialize_pipe_table(&parsed))
}

/// Appends a blank data row to a GFM pipe table and formats the result.
pub fn add_table_row(table_md: &str) -> Option<String> {
    let mut parsed = parse_pipe_table(table_md)?;
    let cols = parsed.alignments.len();
    parsed.rows.push(vec![String::new(); cols]);
    normalize_table(&mut parsed);
    Some(serialize_pipe_table(&parsed))
}

/// Appends a new column (`Col N`) to a GFM pipe table and formats the result.
pub fn add_table_column(table_md: &str) -> Option<String> {
    let mut parsed = parse_pipe_table(table_md)?;
    let next_idx = parsed.headers.len() + 1;
    parsed.headers.push(format!("Col {next_idx}"));
    parsed.alignments.push(AlignMarker::Left);
    for row in &mut parsed.rows {
        row.push(String::new());
    }
    normalize_table(&mut parsed);
    Some(serialize_pipe_table(&parsed))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AlignMarker {
    None,
    Left,
    Center,
    Right,
}

struct ParsedTable {
    headers: Vec<String>,
    alignments: Vec<AlignMarker>,
    rows: Vec<Vec<String>>,
}

fn parse_pipe_table(input: &str) -> Option<ParsedTable> {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() < 2 {
        return None;
    }

    let headers = split_pipe_row(lines[0]);
    let sep_cells = split_pipe_row(lines[1]);
    if headers.is_empty() || sep_cells.is_empty() {
        return None;
    }

    let alignments: Option<Vec<AlignMarker>> = sep_cells
        .iter()
        .map(|cell| parse_alignment_cell(cell))
        .collect();
    let alignments = alignments?;
    if alignments.len() != headers.len() {
        return None;
    }

    let mut rows = Vec::new();
    for line in &lines[2..] {
        rows.push(split_pipe_row(line));
    }

    Some(ParsedTable {
        headers,
        alignments,
        rows,
    })
}

fn split_pipe_row(line: &str) -> Vec<String> {
    let stripped = line.strip_prefix('|').unwrap_or(line);
    let stripped = stripped.strip_suffix('|').unwrap_or(stripped);
    stripped
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

fn parse_alignment_cell(cell: &str) -> Option<AlignMarker> {
    let trimmed = cell.trim();
    if trimmed.is_empty() {
        return None;
    }
    let left = trimmed.starts_with(':');
    let right = trimmed.ends_with(':');
    let core = trimmed.trim_start_matches(':').trim_end_matches(':');
    if core.is_empty() || !core.chars().all(|c| c == '-') {
        return None;
    }
    Some(match (left, right) {
        (true, true) => AlignMarker::Center,
        (true, false) => AlignMarker::Left,
        (false, true) => AlignMarker::Right,
        (false, false) => AlignMarker::None,
    })
}

fn normalize_table(table: &mut ParsedTable) {
    let cols = table.headers.len();
    for row in &mut table.rows {
        row.resize(cols, String::new());
    }
}

fn serialize_pipe_table(table: &ParsedTable) -> String {
    let cols = table.headers.len();
    let mut widths = vec![3usize; cols];

    for (idx, h) in table.headers.iter().enumerate() {
        widths[idx] = widths[idx].max(h.chars().count());
    }
    for row in &table.rows {
        for (idx, cell) in row.iter().enumerate() {
            if let Some(w) = widths.get_mut(idx) {
                *w = (*w).max(cell.chars().count());
            }
        }
    }

    let mut lines = Vec::with_capacity(table.rows.len() + 2);
    lines.push(format_row(&table.headers, &widths));

    let sep_cells: Vec<String> = table
        .alignments
        .iter()
        .zip(&widths)
        .map(|(align, &w)| format_alignment(*align, w))
        .collect();
    lines.push(format!("| {} |", sep_cells.join(" | ")));

    for row in &table.rows {
        lines.push(format_row(row, &widths));
    }

    lines.join("\n")
}

fn format_row(cells: &[String], widths: &[usize]) -> String {
    let formatted: Vec<String> = cells
        .iter()
        .zip(widths)
        .map(|(cell, &w)| {
            let len = cell.chars().count();
            let pad = w.saturating_sub(len);
            format!("{cell}{}", " ".repeat(pad))
        })
        .collect();
    format!("| {} |", formatted.join(" | "))
}

fn format_alignment(align: AlignMarker, width: usize) -> String {
    let w = width.max(3);
    match align {
        AlignMarker::None => "-".repeat(w),
        AlignMarker::Left => format!(":{}", "-".repeat(w.saturating_sub(1))),
        AlignMarker::Right => format!("{}:", "-".repeat(w.saturating_sub(1))),
        AlignMarker::Center => format!(":{}:", "-".repeat(w.saturating_sub(2).max(1))),
    }
}

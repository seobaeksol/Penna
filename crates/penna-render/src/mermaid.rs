use mermaid_rs_renderer::{
    DiagramKind, LayoutConfig, Theme, compute_layout, parse_mermaid, render_svg,
};

use crate::svg::SvgRasterizer;
use crate::types::{RenderError, RgbaImage, ThemeMode};

/// Builds a Mermaid theme matching Penna `PRD-03` Light/Dark design tokens.
pub fn mermaid_theme(mode: ThemeMode) -> Theme {
    let mut theme = Theme::modern();
    theme.font_family = "Inter, Pretendard, Malgun Gothic, Segoe UI, sans-serif".to_string();
    match mode {
        ThemeMode::Light => {
            theme.background = "#FFFFFF".to_string();
            theme.primary_color = "#F6F8FA".to_string();
            theme.primary_text_color = "#1F2328".to_string();
            theme.primary_border_color = "#D0D7DE".to_string();
            theme.line_color = "#57606A".to_string();
            theme.secondary_color = "#F0F6FF".to_string();
            theme.tertiary_color = "#F3F5F8".to_string();
            theme.edge_label_background = "#FFFFFF".to_string();
            theme.cluster_background = "#F6F8FA".to_string();
            theme.cluster_border = "#E5E7EB".to_string();
            theme.text_color = "#1F2328".to_string();
            theme.sequence_actor_fill = "#F6F8FA".to_string();
            theme.sequence_actor_border = "#2563EB".to_string();
            theme.sequence_actor_line = "#8B949E".to_string();
            theme.sequence_note_fill = "#FFFBEB".to_string();
            theme.sequence_note_border = "#9A6700".to_string();
            theme.sequence_activation_fill = "#F0F6FF".to_string();
            theme.sequence_activation_border = "#0969DA".to_string();
        }
        ThemeMode::Dark => {
            theme.background = "#14161A".to_string();
            theme.primary_color = "#1E2128".to_string();
            theme.primary_text_color = "#E6EDF3".to_string();
            theme.primary_border_color = "#3A3F4B".to_string();
            theme.line_color = "#8B949E".to_string();
            theme.secondary_color = "#1A1D24".to_string();
            theme.tertiary_color = "#161920".to_string();
            theme.edge_label_background = "#14161A".to_string();
            theme.cluster_background = "#181B21".to_string();
            theme.cluster_border = "#303642".to_string();
            theme.text_color = "#E6EDF3".to_string();
            theme.sequence_actor_fill = "#1E2128".to_string();
            theme.sequence_actor_border = "#3A3F4B".to_string();
            theme.sequence_actor_line = "#4B5262".to_string();
            theme.sequence_note_fill = "#1F242C".to_string();
            theme.sequence_note_border = "#D29922".to_string();
            theme.sequence_activation_fill = "#252A34".to_string();
            theme.sequence_activation_border = "#6B7280".to_string();
        }
    }
    theme
}

/// Parses, lays out, and renders Mermaid source to SVG without Node.js or Chromium (`ADR-05`).
///
/// Wraps rendering in `catch_unwind` and checks for empty/unparsed diagrams so invalid
/// Mermaid blocks always degrade safely to `Err(RenderError::Mermaid(...))`.
pub fn render_mermaid_svg(source: &str, mode: ThemeMode) -> Result<String, RenderError> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return Err(RenderError::Mermaid("empty mermaid diagram".to_string()));
    }
    validate_mermaid_header(trimmed).map_err(RenderError::Mermaid)?;

    let source_owned = trimmed.to_string();
    let theme = mermaid_theme(mode);
    let config = LayoutConfig {
        max_label_width_chars: 48,
        ..LayoutConfig::default()
    };

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let parsed = parse_mermaid(&source_owned).map_err(|err| err.to_string())?;
        if is_empty_parsed_graph(&parsed.graph) {
            return Err("diagram parsed with no recognizable elements".to_string());
        }
        let layout = compute_layout(&parsed.graph, &theme, &config);
        let svg = render_svg(&layout, &theme, &config);
        if svg.trim().is_empty() {
            return Err("mermaid produced empty SVG".to_string());
        }
        Ok(svg)
    }));

    match outcome {
        Ok(Ok(svg)) => Ok(svg),
        Ok(Err(msg)) => Err(RenderError::Mermaid(msg)),
        Err(_) => Err(RenderError::Mermaid(
            "mermaid renderer panicked on diagram".to_string(),
        )),
    }
}

/// Renders Mermaid source directly to an unpremultiplied RGBA8 bitmap via `resvg`/`tiny-skia`.
pub fn render_mermaid_rgba(
    rasterizer: &SvgRasterizer,
    source: &str,
    mode: ThemeMode,
    scale_factor: f32,
    max_width_px: u32,
) -> Result<RgbaImage, RenderError> {
    let svg = render_mermaid_svg(source, mode)?;
    rasterizer.rasterize_svg(&svg, scale_factor, max_width_px)
}

fn validate_mermaid_header(source: &str) -> Result<(), String> {
    let Some(header) = source
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with("%%"))
    else {
        return Err("empty mermaid diagram".to_string());
    };

    let mut tokens = header.split_whitespace();
    let Some(first) = tokens.next() else {
        return Err("empty mermaid header".to_string());
    };
    let first_lower = first.to_ascii_lowercase();

    if first_lower == "flowchart" || first_lower == "graph" {
        let dir = tokens.next().map(str::to_ascii_uppercase);
        let extra = tokens.next();
        let valid_dir = matches!(dir.as_deref(), Some("TD" | "TB" | "BT" | "RL" | "LR"));
        if valid_dir && extra.is_none() {
            return Ok(());
        }
        return Err(format!(
            "Invalid mermaid header: \"{header}\". Expected \"graph TD\", \"flowchart LR\", \"stateDiagram-v2\", etc."
        ));
    }

    let known_kind = matches!(
        first_lower.as_str(),
        "sequencediagram"
            | "statediagram"
            | "statediagram-v2"
            | "classdiagram"
            | "classdiagram-v2"
            | "erdiagram"
            | "gantt"
            | "pie"
            | "gitgraph"
            | "journey"
            | "mindmap"
            | "timeline"
            | "quadrantchart"
            | "xychart-beta"
            | "requirementdiagram"
            | "c4context"
            | "sankey-beta"
            | "block-beta"
            | "packet-beta"
            | "kanban"
            | "architecture-beta"
    );
    if known_kind {
        Ok(())
    } else {
        Err(format!("Invalid mermaid header: \"{header}\""))
    }
}

fn is_empty_parsed_graph(graph: &mermaid_rs_renderer::Graph) -> bool {
    match graph.kind {
        DiagramKind::Sequence => graph.sequence_participants.is_empty() && graph.edges.is_empty(),
        DiagramKind::Pie => graph.pie_slices.is_empty(),
        DiagramKind::Gantt => graph.gantt_tasks.is_empty(),
        DiagramKind::Quadrant => graph.quadrant.points.is_empty(),
        DiagramKind::Mindmap => graph.mindmap.nodes.is_empty() && graph.nodes.is_empty(),
        DiagramKind::Timeline => graph.timeline.events.is_empty() && graph.nodes.is_empty(),
        DiagramKind::XYChart => graph.xychart.series.is_empty(),
        _ => graph.nodes.is_empty() && graph.edges.is_empty() && graph.subgraphs.is_empty(),
    }
}

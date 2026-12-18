use std::path::Path;

use penna_core::parse_document;
use penna_render::{ThemeMode, export_html, export_pdf};

#[test]
fn export_html_and_pdf_render_kitchen_sink_cleanly() -> Result<(), String> {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("tests")
        .join("fixtures")
        .join("kitchen-sink.md");
    let raw = std::fs::read_to_string(&fixture).map_err(|e| e.to_string())?;
    let doc = parse_document(&raw);

    let html = export_html(&doc, ThemeMode::Dark, "Kitchen Sink", fixture.parent());
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<svg"));
    assert!(html.contains("alert-note"));
    assert!(html.contains("<table class=\"gfm\">"));
    assert!(html.contains("penna-carousel"));

    let pdf = export_pdf(&doc, ThemeMode::Light, "Kitchen Sink", fixture.parent())
        .map_err(|e| e.to_string())?;
    assert!(pdf.starts_with(b"%PDF-1.4"));
    let pdf_str = String::from_utf8_lossy(&pdf);
    assert!(pdf_str.contains("/Type /Page"));
    assert!(pdf_str.contains("/Subtype /Image"));
    assert!(pdf_str.ends_with("%%EOF\n"));
    Ok(())
}

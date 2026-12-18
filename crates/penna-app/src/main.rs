#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Native desktop shell binary entry point for Penna.

use std::process::ExitCode;

fn main() -> ExitCode {
    penna_app::run_cli()
}

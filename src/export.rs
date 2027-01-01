use rfd::FileDialog;
use std::fs;
use std::path::PathBuf;
use slint::Weak;
use crate::AppWindow;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;

/// Prompts the user with a native save dialog and writes the diff lines to disk.
/// Returns `Ok(Some(path))` when saved, `Ok(None)` if the user cancels the dialog,
/// or `Err(message)` if writing the file fails.
pub fn save_diff_with_dialog(lines: &[String], days: u32) -> Result<Option<PathBuf>, String> {
    let default_name = format!("frc2026-diff-{days}d.txt");

    let Some(path) = FileDialog::new()
        .set_file_name(&default_name)
        .add_filter("Text / Diff", &["txt", "diff", "log"])
        .save_file()
    else {
        return Ok(None);
    };

    let content = lines.join("\n");
    eprintln!(
        "[save_diffs] path={}, lines={}, bytes={}, preview={:?}",
        path.display(),
        lines.len(),
        content.len(),
        content.chars().take(120).collect::<String>());
    fs::write(&path, content)
        .map_err(|e| format!("Failed to write diff to {}: {e}", path.display()))?;

    Ok(Some(path))
}
fn parse_days(days_str: &str) -> u32 {
    days_str
        .split_whitespace()
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7)
}
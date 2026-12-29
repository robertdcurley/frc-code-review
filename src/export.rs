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
pub fn trigger_export_async(
    ui_handle: Weak<AppWindow>,
    cached_lines: Arc<Mutex<Vec<String>>>,
    days_str: &str,
) {
    let days = parse_days(days_str);
    let cached_len = cached_lines.lock().map(|g| g.len()).unwrap_or(0);
    eprintln!("[export] days_str={days_str:?} -> days={days}, cached_lines.len()={cached_len}");

    if let Some(ui) = ui_handle.upgrade() {
        ui.set_is_busy(true);
    }

    thread::spawn(move || {
        let lines_clone: Vec<String> = cached_lines
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();

        eprintln!("[export] lines_clone.len() = {}, days = {}", lines_clone.len(), days);

        let result: Result<Option<std::path::PathBuf>, String> =
            crate::export::save_diff_with_dialog(&lines_clone, days);

        eprintln!("[export] result = {result:?}");

        let _ = ui_handle.upgrade_in_event_loop(move |ui: AppWindow| {
            ui.set_is_busy(false);

            match result {
                Ok(Some(path)) => {
                    ui.set_dialog_message(format!("Saved diff to:\n{}", path.display()).into());
                    ui.set_show_dialog(true);
                }
                Ok(None) => {}
                Err(err_msg) => {
                    ui.set_dialog_message(err_msg.into());
                    ui.set_show_dialog(true);
                }
            }
        });
    });
}
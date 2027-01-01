use slint::{ComponentHandle, Weak};
use std::sync::{Arc, Mutex};
use std::thread;
use crate::AppWindow;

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
    let lines_clone = cached_lines.lock().map(|g| g.clone()).unwrap_or_default();

    if let Some(ui) = ui_handle.upgrade() {
        ui.set_is_busy(true);
    }

    thread::spawn(move || {
        let result = crate::export::save_diff_with_dialog(&lines_clone, days);

        eprintln!("[save_diffs] lines_clone len = {}, result = {:?}",lines_clone.len(),result
        );

        let _ = ui_handle.upgrade_in_event_loop(move |ui| {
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
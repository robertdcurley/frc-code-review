use slint::Model;
use std::path::Path;
use std::sync::{Arc, Mutex};
mod save_diffs;
use save_diffs::trigger_export_async;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::fs;

mod github_fetcher;
mod repo;
mod export;
mod artifacts;

use artifacts::{build_diff_artifact_path, DiffArtifactReport};
slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
let ui = AppWindow::new()?;
let cached_lines = Arc::new(Mutex::new(Vec::<String>::new()));
let repo_dir = Path::new("/tmp/ironclaw-972/FRC2026");


// Kick off initial diff load in the background before ui.run()

    let script_path: PathBuf = std::env::var_os("FRC_DIFF_SCRIPT")
    .map(PathBuf::from)
    .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/weekly_diff.sh"));
    let days = 7;
    let cache_clone = Arc::clone(&cached_lines);
    let ui_handle = ui.as_weak();
    let initial_subsystem = ui.get_selected_item().to_string(); // match your Slint prop name
    let repo_dir = repo_dir.clone(); // if you already have a PathBuf in scope

    std::thread::spawn(move || {
    match update_diff_cache(&script_path, days, &cache_clone, false) {
        Ok(report) => {
            eprintln!("[startup] report={report:?}");
            // Swap `report.lines` for the real field on `DiffArtifactReport` (e.g. `report.diff_lines`,
            // or load lines from the report's output file path).
            let lines: Vec<String> = std::fs::read_to_string(&report.path)
            .map(|content| content.lines().map(str::to_owned).collect())
            .unwrap_or_default();          
            if let Ok(mut guard) = cache_clone.lock() {
                *guard = lines;
            }
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_handle.upgrade() {
                    ui.set_is_busy(false);
                }
            });
        }
        Err(err) => {
            eprintln!("[startup] update_diff_cache failed: {err}");
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_handle.upgrade() {
                    ui.set_dialog_message(format!("Diff load failed: {err}").into());
                    ui.set_show_dialog(true);
                    ui.set_is_busy(false);
                }
            });
        }
    }
});

    // Return number of days selected in Slint GUI, default to 7 if parsing fails
    let diff_days_text = ui.get_diff_days();
    let parsed_days: u32 = diff_days_text
        .split_whitespace()
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);

    let lines = Arc::clone(&cached_lines);

    ui.on_export_diff({
        let ui_handle = ui.as_weak();
        let lines = Arc::clone(&cached_lines);
        move |days_str| {
            let cached_len = lines.lock().map(|g| g.len()).unwrap_or(0);
            eprintln!("[main] on_export_diff days_str={days_str:?}, cached_len={cached_len}");
            save_diffs::trigger_export_async(
                ui_handle.clone(),
                Arc::clone(&lines),
                &days_str.to_string(),
            );
        }
    });

    ui.on_days_changed({
        let ui_handle: slint::Weak<AppWindow> = ui.as_weak();
        let lines = Arc::clone(&cached_lines);
        move |days_str| {
        }
    });

    // Replaces the existing cached vector rather than appending
 

    // Get list of subsystems to be displayed in Slint GUI//
    // This is for subysystem AI analysis (e.g. claude, gemini etc.)
    
    let fetched_items: Vec<String> = match github_fetcher::fetch_github_items() {
        Ok(items) if !items.is_empty() => items,
        Ok(_) => vec!["(No subsystems found)".to_string()],
        Err(err) => {
            eprintln!("Failed to load GitHub subsystems: {err}");
            vec!["(Error loading subsystems)".to_string()]
        }
    };

    fn parse_days(days_str: &str) -> u32 {
    days_str
        .split_whitespace()
        .next()
        .and_then(|token| token.parse::<u32>().ok())
        .unwrap_or(90)
}      

    // Convert vector of strings read into shared vector for Slint
    
    let slint_strings: Vec<slint::SharedString> = fetched_items
        .into_iter()
        .map(slint::SharedString::from)
        .collect();

    //
    let model = std::rc::Rc::new(slint::VecModel::from(slint_strings));
    ui.set_github_items(model.into());

    if let Some(first) = ui.get_github_items().row_data(0) {
        ui.set_selected_item(first);
    }

    // Weak handle lets code inside `on_item_selected` read/write UI properties safely
    let ui_weak = ui.as_weak();
    ui.on_item_selected(move |value| {
        println!("Selected subsystem: {}", value);

        if let Some(ui) = ui_weak.upgrade() {
            ui.set_selected_item(value.clone());
            // Example: run additional Rust logic using `value.as_str()`
            // analyze_subsystem(value.as_str());
        }
    });

    fn update_diff_cache(
        script_path: &Path,
        days: u32,
        cached_lines: &Arc<Mutex<Vec<String>>>,
        echo_stdout: bool,
    ) -> Result<DiffArtifactReport, String> {
        eprintln!("[debug] calling update_diff_cache from update_diff_cache: {}, days: {}", script_path.display(), days);
        let lines = repo::run_weekly_diff(script_path, days).map_err(|e| e.to_string())?;

        if echo_stdout {
            for line in &lines {
                println!("{line}");
            }
        }

        let line_count = lines.len();    
        println!("number of lines generated: {line_count}");
        
        let mut guard = cached_lines
            .lock()
            .map_err(|_| "diff cache mutex poisoned".to_string())?;
        *guard = lines;

  let path = std::path::PathBuf::from("diff_report.txt"); // replace with your actual output filename
    let bytes = std::fs::metadata(&path)
    .map(|m| m.len() as usize)
    .unwrap_or(0);      

    Ok(DiffArtifactReport {
        lines: line_count,
        bytes,
        path,
    })
    }

    fn write_diff_artifact_from_cache(
        cached_lines: &Arc<Mutex<Vec<String>>>,
        days: u32,
    ) -> Result<DiffArtifactReport, String> {
        let snapshot: Vec<String> = {
            let guard = cached_lines
                .lock()
                .map_err(|_| "diff cache mutex poisoned".to_string())?;
            guard.clone()
        };

        let out_path = build_diff_artifact_path(days);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }

        let mut file = File::create(&out_path)
            .map_err(|e| format!("failed to create {}: {e}", out_path.display()))?;

        let mut bytes_written = 0usize;
        for line in &snapshot {
            file.write_all(line.as_bytes())
                .map_err(|e| format!("write error on {}: {e}", out_path.display()))?;
            file.write_all(b"\n")
                .map_err(|e| format!("write error on {}: {e}", out_path.display()))?;
            bytes_written += line.len() + 1;
        }
        file.flush()
            .map_err(|e| format!("flush error on {}: {e}", out_path.display()))?;

        Ok(DiffArtifactReport {
            path: out_path,
            bytes: bytes_written,
            lines: snapshot.len(),
        })
    }
fn run_generate_diff_job(
    ui_handle: slint::Weak<AppWindow>,
    script_path: PathBuf,
    cached_lines: Arc<Mutex<Vec<String>>>,
    days:u32,
    )   {
    let repo_dir = PathBuf::from("/tmp").join("ironclaw-972");
    eprintln!("[run_generate_diff_job] repo_dir = {}", repo_dir.display());

    std::thread::spawn(move || {
    if !repo_dir.exists() {
        println!("Repository not found at {}, cloning...", repo_dir.display());
        if let Err(err) = repo::clone_ironclaw_git_repo() {
            let msg = format!("Clone failed: {err}");
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = ui_handle.upgrade() else {
                    return;
                };
                ui.set_is_busy(false);
                ui.set_dialog_message(msg.into());
            });
            return;
        }
    }

        let outcome = update_diff_cache(&script_path, days, &cached_lines, false)
            .and_then(|_| write_diff_artifact_from_cache(&cached_lines, days));

        println!("Diff generation cached_lines: {:?}", cached_lines.lock().map(|g| g.len()).unwrap_or(0));

        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = ui_handle.upgrade() else {
                return;
            };
            ui.set_is_busy(false);

        match outcome {
            Ok(report) => match std::fs::read_to_string(&report.path) {
                Ok(content) => {
                    let lines: Vec<String> = content.lines().map(str::to_owned).collect();
                    let actual_lines = lines.len();

                    if let Ok(mut guard) = cache_clone.lock() {
                        *guard = lines;
                    }

                    ui.set_dialog_message(
                        format!(
                            "Wrote {} lines ({} bytes) to {} [cached {actual_lines}]",
                            report.lines,
                            report.bytes,
                            report.path.display()
                        )
                        .into(),
                    );
                }
                Err(err) => {
                    ui.set_dialog_message(
                        format!(
                            "Wrote {} lines ({} bytes) to {}, but failed to read back for cache: {err}",
                            report.lines,
                            report.bytes,
                            report.path.display()
                        )
                        .into(),
                    );
                }
            },
            Err(err) => {
                ui.set_dialog_message(format!("Diff load failed: {err}").into());
            }
        }
        });
    });
}
    ui.run()?;
    Ok(())
}
use slint::Model;
use std::path::Path;
use std::sync::{Arc, Mutex};
use export::trigger_export_async;

mod github_fetcher;
mod repo;
mod export;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = AppWindow::new()?;


    if let Err(err) = repo::clone_ironclaw_git_repo() {
        eprintln!("{err}");
    }


    // Return number of days selected in Slint GUI, default to 7 if parsing fails
    let diff_days_text = ui.get_diff_days();
    let parsed_days: u32 = diff_days_text
        .split_whitespace()
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);

    // TEMP TEST: override UI selection to pull a wider git window.
    let days: u32 = 90;
    let _ = parsed_days; // keeps the parser exercised without unused warnings during testing

    let script_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/weekly_diff.sh");

   let cached_lines = Arc::new(Mutex::new(Vec::<String>::new()));

    match repo::run_weekly_diff(&script_path, days) {
        Ok(lines) => {
            for line in &lines {
                println!("{line}");
            }
            if let Ok(mut guard) = cached_lines.lock() {
                *guard = lines;
            }
        }
        Err(err) => eprintln!("{err}"),
    }

    // Handle file save button click from Slint GUIcar

    let cached_lines = Arc::new(Mutex::new(Vec::<String>::new()));

    ui.on_export_diff({
        let ui_handle = ui.as_weak();
        let lines = Arc::clone(&cached_lines);
        move |days_str| {
            let cached_len = lines.lock().map(|g| g.len()).unwrap_or(0);
            eprintln!("[main] on_export_diff days_str={days_str:?}, cached_len={cached_len}");
            trigger_export_async(ui_handle.clone(), Arc::clone(&lines), days_str.as_str());
        }
    });

  ui.on_download_diff({
        let ui_handle = ui.as_weak();
        let lines = Arc::clone(&cached_lines);
        move |days_str| {
            refresh_diff_cache(ui_handle.clone(), Arc::clone(&lines), days_str.to_string());
        }
    });

    ui.on_days_changed({
        let ui_handle: slint::Weak<AppWindow> = ui.as_weak();
        let lines = Arc::clone(&cached_lines);
        move |days_str| {
            refresh_diff_cache(ui_handle.clone(), Arc::clone(&lines), days_str.to_string());
        }
    });

    // Replaces the existing cached vector rather than appending
 fn refresh_diff_cache(
    ui_handle: slint::Weak<AppWindow>,
    cached_lines: Arc<Mutex<Vec<String>>>,
    days_str: String,
) {
    let days = parse_days(&days_str);
    eprintln!("[diff] refreshing cache for days_str={days_str:?} -> days={days}");

    //  Set the UI to busy state while the diff is being computed
    if let Some(ui) = ui_handle.upgrade() {
        ui.set_is_busy(true);
    }


    // Set the path to the weekly_diff.sh script relative to the Cargo manifest directory 
    let script_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/weekly_diff.sh");

    // Spawn a new thread to run the weekly diff and update the cache 
    std::thread::spawn(move || {
        let new_lines = match repo::run_weekly_diff(&script_path, days) {
            Ok(lines) => lines,
            Err(err) => {
                eprintln!("[diff] run_weekly_diff failed: {err}");
                Vec::new()
            }
        };
        let count = new_lines.len();

        // Control
        if let Ok(mut guard) = cached_lines.lock() {
            *guard = new_lines;
        }
        eprintln!("[diff] updated cached_lines count={count} for days={days}");

        let ui_for_loop = ui_handle.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = ui_for_loop.upgrade() {
                ui.set_is_busy(false);
            }
        });
    });
}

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

    ui.run()?;
    Ok(())
}

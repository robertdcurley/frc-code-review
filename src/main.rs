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
    let days: u32 = diff_days_text
        .split_whitespace()
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);

    let script_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/weekly_diff.sh");

    match repo::run_weekly_diff(&script_path, days) {
        Ok(lines) => {
            for line in &lines {
                println!("{line}");
            }
        }
        Err(err) => eprintln!("{err}"),
    }   

    // Handle file save button click from Slint GUI

    let cached_lines = Arc::new(Mutex::new(Vec::<String>::new()));

    ui.on_export_diff({
        let ui_handle = ui.as_weak();
        let lines = Arc::clone(&cached_lines);
        move |days_str| {
            trigger_export_async(ui_handle.clone(), Arc::clone(&lines), days_str.as_str());
        }
    });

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

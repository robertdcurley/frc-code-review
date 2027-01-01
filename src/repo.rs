use std::env::current_dir;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;


pub fn reset_staging_dir() -> Result<(), String> {
    let staging_dir = Path::new("/tmp/ironclaw-972");
    if staging_dir.exists() {
        fs::remove_dir_all(staging_dir)
            .map_err(|e| format!("Failed to remove {}: {e}", staging_dir.display()))?;
    }
    Ok(())
}

pub fn clone_ironclaw_git_repo() -> Result<Vec<String>, String> {
    reset_staging_dir()?;

    println!("Cloning iron-claw-972/FRC2026 into /tmp/ironclaw-972/FRC2026...");
    let dest_parent = Path::new("/tmp/ironclaw-972");
    fs::create_dir_all(dest_parent)
        .map_err(|e| format!("Failed to create {}: {e}", dest_parent.display()))?;

    let repo_url = "https://github.com/iron-claw-972/FRC2026.git";
    let output = Command::new("git")
        .current_dir(dest_parent)
        .args(["clone", repo_url])
        .output()
        .map_err(|e| format!("Failed to spawn git: {e}"))?;

    println!("Clone output: {}", String::from_utf8_lossy(&output.stdout));

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git clone failed: {}", stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    let lines: Vec<String> = stdout
        .lines()
        .chain(stderr.lines())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();

    Ok(lines)
}
 
 
    // Resolve the script path relative to the project/current dir before changing .current_dir(...)
 
    pub fn run_weekly_diff(script_path: &Path, days: u32) -> Result<Vec<String>, String> {
        eprintln!("[debug] entering run_weekly_diff, days={days}");
        let repo_dir = Path::new("/tmp/ironclaw-972/FRC2026");
        if !repo_dir.exists() {
            return Err(format!(
            "Cloned repository not found at {}; clone it first",
            repo_dir.display()
            ));
        }
    let script_path: PathBuf = std::env::var_os("FRC_DIFF_SCRIPT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/weekly_diff.sh")
        });

    if !script_path.exists() {
        return Err(format!(
            "diff script not found at {}",
            script_path.display()
        ));
    }

    eprintln!("[debug] entering run_weekly_diff, days={days}");
    eprintln!("[debug] Running diff script: {}", script_path.display());
    eprintln!(
        "[debug] Current Directory: {}",
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("unknown"))
            .display()
    );

    let script_display = script_path.display().to_string();
    let output = Command::new(&script_path)
        .current_dir(repo_dir)
        .arg(days.to_string())
        .output()
        .map_err(|e| format!("Failed to run {script_display}: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "weekly_diff.sh failed: {} {}",
            stderr.trim(),
            stdout.trim()
        ));
    }

    let lines = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();

    Ok(lines)
}
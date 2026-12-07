use std::fs;
use std::path::Path;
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

    let dest_parent = Path::new("/tmp/ironclaw-972");
    fs::create_dir_all(dest_parent)
        .map_err(|e| format!("Failed to create {}: {e}", dest_parent.display()))?;

    let repo_url = "https://github.com/iron-claw-972/FRC2026.git";
    let output = Command::new("git")
        .current_dir(dest_parent)
        .args(["clone", repo_url])
        .output()
        .map_err(|e| format!("Failed to spawn git: {e}"))?;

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
        let repo_dir = Path::new("/tmp/ironclaw-972/FRC2026");
        if !repo_dir.exists() {
            return Err(format!(
            "Cloned repository not found at {}; clone it first",
            repo_dir.display()
            ));
        }

    let output = Command::new(script_path)
        .current_dir(repo_dir)
        .arg(days.to_string())
        .output()
        .map_err(|e| format!("Failed to run {}: {e}", script_path.display()))?;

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
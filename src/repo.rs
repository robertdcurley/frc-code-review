use std::error::Error;
use std::fs;
use std::process::Command;

pub fn clone_ironclaw_git_repo() -> Result<Vec<String>, Box<dyn Error>> {
    let parent_dir = "/tmp/ironclaw-972";
    fs::create_dir_all(parent_dir)?;

    let output = Command::new("git")
        .current_dir(parent_dir)
        .args(["clone", "https://github.com/iron-claw-972/FRC2026.git"])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "git clone failed ({}): {}",
            output.status,
            stderr.trim()
        )
        .into());
    }

    let mut lines = Vec::new();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    for line in stdout.lines().chain(stderr.lines()) {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_string());
        }
    }

    Ok(lines)
}
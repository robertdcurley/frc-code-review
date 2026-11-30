use serde::Deserialize;
use std::error::Error;

const SUBSYSTEMS_URL: &str =
    "https://api.github.com/repos/iron-claw-972/FRC2026/contents/src/main/java/frc/robot/subsystems";

#[derive(Deserialize)]
struct GithubContentEntry {
    name: String,
    #[serde(rename = "type")]
    entry_type: String,
}

pub fn fetch_github_items() -> Result<Vec<String>, Box<dyn Error>> {
  let entries: Vec<GithubContentEntry> = ureq::get(SUBSYSTEMS_URL)
    .set("User-Agent", "frc-subsystem-picker")
    .set("Accept", "application/vnd.github+json")
    .call()?
    .into_json()?;

    let mut dirs: Vec<String> = entries
        .into_iter()
        .filter(|entry| entry.entry_type == "dir")
        .map(|entry| entry.name)
        .collect();

    dirs.sort();
    Ok(dirs)
}

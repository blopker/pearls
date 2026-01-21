use crate::store;
use anyhow::Result;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// The reference line to add to CLAUDE.md
const CLAUDE_MD_REFERENCE: &str = "\n@.pearls/CLAUDE.md\n";

/// The settings.local.json content for Claude Code permissions
const CLAUDE_SETTINGS: &str = r#"{
  "permissions": {
    "allow": [
      "Bash(pearl *)"
    ]
  }
}
"#;

/// Initialize a new pearls repository in the current directory
pub fn run() -> Result<()> {
    let current_dir = env::current_dir()?;
    let (pearls_dir, is_new) = store::init_repository(&current_dir)?;

    if is_new {
        println!("Initialized pearls repository in {}", pearls_dir.display());
        println!("Issues will be stored in {}/issues.jsonl", pearls_dir.display());
    } else {
        println!("Updated templates in {}", pearls_dir.display());
    }

    // Append reference to project CLAUDE.md
    let claude_md_path = current_dir.join("CLAUDE.md");
    append_claude_reference(&claude_md_path)?;

    // Create .claude/settings.local.json
    let claude_dir = current_dir.join(".claude");
    create_claude_settings(&claude_dir)?;

    Ok(())
}

/// Append the .pearls/CLAUDE.md reference to the project's CLAUDE.md
fn append_claude_reference(path: &Path) -> Result<()> {
    // Check if file exists and already contains the reference
    if path.exists() {
        let content = fs::read_to_string(path)?;
        if content.contains("@.pearls/CLAUDE.md") {
            return Ok(());
        }
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    file.write_all(CLAUDE_MD_REFERENCE.as_bytes())?;
    println!("Added @.pearls/CLAUDE.md reference to CLAUDE.md");

    Ok(())
}

/// Create .claude/settings.local.json with pearl permissions
fn create_claude_settings(claude_dir: &Path) -> Result<()> {
    let settings_path = claude_dir.join("settings.local.json");

    // Don't overwrite existing settings
    if settings_path.exists() {
        println!(
            "Note: {} already exists, skipping. Add '\"Bash(pearl *)\"' to permissions.allow manually.",
            settings_path.display()
        );
        return Ok(());
    }

    fs::create_dir_all(claude_dir)?;
    fs::write(&settings_path, CLAUDE_SETTINGS)?;
    println!("Created {} with pearl permissions", settings_path.display());

    Ok(())
}

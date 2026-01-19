use crate::output::{format_issue_line, output_issue_json};
use crate::store;
use anyhow::Result;
use colored::Colorize;

pub enum LabelAction {
    Add { id: String, labels: Vec<String> },
    Remove { id: String, labels: Vec<String> },
}

pub struct LabelOptions {
    pub action: LabelAction,
    pub json: bool,
}

/// Manage issue labels
pub fn run(options: LabelOptions) -> Result<()> {
    let path = store::issues_path()?;

    match options.action {
        LabelAction::Add { id, labels } => {
            let mut issue = store::load_one(&path, &id)?
                .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", id))?;

            let mut added = Vec::new();
            for label in labels {
                if !issue.has_label(&label) {
                    issue.add_label(label.clone());
                    added.push(label);
                }
            }

            if !added.is_empty() {
                store::update_issue(&path, &issue)?;

                if !options.json {
                    println!(
                        "Added label(s) {} to {}",
                        added.join(", ").magenta(),
                        id.cyan()
                    );
                }
            } else if !options.json {
                println!("No new labels added (already present).");
            }

            if options.json {
                println!("{}", output_issue_json(&issue));
            } else {
                println!("{}", format_issue_line(&issue));
            }
        }

        LabelAction::Remove { id, labels } => {
            let mut issue = store::load_one(&path, &id)?
                .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", id))?;

            let mut removed = Vec::new();
            for label in labels {
                if issue.remove_label(&label) {
                    removed.push(label);
                }
            }

            if !removed.is_empty() {
                store::update_issue(&path, &issue)?;

                if !options.json {
                    println!(
                        "Removed label(s) {} from {}",
                        removed.join(", ").magenta(),
                        id.cyan()
                    );
                }
            } else if !options.json {
                println!("No labels removed (not found).");
            }

            if options.json {
                println!("{}", output_issue_json(&issue));
            } else {
                println!("{}", format_issue_line(&issue));
            }
        }
    }

    Ok(())
}

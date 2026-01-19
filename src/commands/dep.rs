use crate::output::{format_issue_line, output_issue_json};
use crate::ready::get_blockers;
use crate::store;
use anyhow::Result;
use colored::Colorize;

pub enum DepAction {
    Add {
        id: String,
        blocked_by: Option<String>,
        related: Option<String>,
    },
    Remove {
        id: String,
        blocked_by: Option<String>,
        related: Option<String>,
    },
    Tree {
        id: String,
    },
}

pub struct DepOptions {
    pub action: DepAction,
    pub json: bool,
}

/// Manage dependencies
pub fn run(options: DepOptions) -> Result<()> {
    let path = store::issues_path()?;

    match options.action {
        DepAction::Add {
            id,
            blocked_by,
            related,
        } => {
            let mut issue = store::load_one(&path, &id)?
                .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", id))?;

            let mut changed = false;

            if let Some(blocker_id) = blocked_by {
                // Validate blocker exists
                if !store::exists(&path, &blocker_id)? {
                    anyhow::bail!("Blocker issue '{}' not found", blocker_id);
                }

                // Check for self-reference
                if blocker_id == id {
                    anyhow::bail!("An issue cannot block itself");
                }

                issue.add_blocker(blocker_id.clone());
                changed = true;

                if !options.json {
                    println!("Added: {} is blocked by {}", id.cyan(), blocker_id.cyan());
                }
            }

            if let Some(related_id) = related {
                // Validate related exists
                if !store::exists(&path, &related_id)? {
                    anyhow::bail!("Related issue '{}' not found", related_id);
                }

                // Check for self-reference
                if related_id == id {
                    anyhow::bail!("An issue cannot be related to itself");
                }

                issue.add_related(related_id.clone());
                changed = true;

                if !options.json {
                    println!("Added: {} is related to {}", id.cyan(), related_id.cyan());
                }
            }

            if changed {
                store::update_issue(&path, &issue)?;
            }

            if options.json {
                println!("{}", output_issue_json(&issue));
            }
        }

        DepAction::Remove {
            id,
            blocked_by,
            related,
        } => {
            let mut issue = store::load_one(&path, &id)?
                .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", id))?;

            let mut changed = false;

            if let Some(blocker_id) = blocked_by {
                if issue.remove_blocker(&blocker_id) {
                    changed = true;
                    if !options.json {
                        println!(
                            "Removed: {} is no longer blocked by {}",
                            id.cyan(),
                            blocker_id.cyan()
                        );
                    }
                } else if !options.json {
                    println!("{} was not blocked by {}", id, blocker_id);
                }
            }

            if let Some(related_id) = related {
                if issue.remove_related(&related_id) {
                    changed = true;
                    if !options.json {
                        println!(
                            "Removed: {} is no longer related to {}",
                            id.cyan(),
                            related_id.cyan()
                        );
                    }
                } else if !options.json {
                    println!("{} was not related to {}", id, related_id);
                }
            }

            if changed {
                store::update_issue(&path, &issue)?;
            }

            if options.json {
                println!("{}", output_issue_json(&issue));
            }
        }

        DepAction::Tree { id } => {
            let issue = store::load_one(&path, &id)?
                .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", id))?;

            let all_issues = store::load_all(&path)?;
            let blockers = get_blockers(&all_issues, &id);

            if options.json {
                let blocker_ids: Vec<&str> = blockers.iter().map(|i| i.id.as_str()).collect();
                let json = serde_json::json!({
                    "issue": {
                        "id": issue.id,
                        "title": issue.title,
                    },
                    "blockers": blocker_ids,
                });
                println!("{}", serde_json::to_string_pretty(&json)?);
            } else {
                println!("Dependency tree for {}:\n", id.cyan());
                println!("{}", format_issue_line(&issue));

                if blockers.is_empty() {
                    println!("\n  No blockers (ready to work on)");
                } else {
                    println!("\n  Blocked by:");
                    for blocker in &blockers {
                        println!("    {}", format_issue_line(blocker));
                    }
                }
            }
        }
    }

    Ok(())
}

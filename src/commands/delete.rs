use crate::store;
use anyhow::Result;

pub struct DeleteOptions {
    pub ids: Vec<String>,
    pub force: bool,
    pub json: bool,
}

/// Delete one or more issues
pub fn run(options: DeleteOptions) -> Result<()> {
    let path = store::issues_path()?;
    let mut deleted = Vec::new();
    let mut errors = Vec::new();

    // Pre-load all issues for dependency checking if not forcing
    let all_issues = if !options.force {
        store::load_all(&path)?
    } else {
        Vec::new()
    };

    for id in &options.ids {
        // Check if issue exists
        let issue = match store::load_one(&path, id)? {
            Some(i) => i,
            None => {
                errors.push(format!("Issue '{}' not found", id));
                continue;
            }
        };

        if !options.force {
            // Check for children
            let children = store::load_filtered(&path, &format!(r#""pa":"{}""#, id))?;
            if !children.is_empty() {
                errors.push(format!(
                    "Issue '{}' has {} child issue(s). Use --force to delete anyway.",
                    id,
                    children.len()
                ));
                continue;
            }

            // Check for issues that depend on this one
            let dependents: Vec<_> = all_issues
                .iter()
                .filter(|i| i.blocked_by.contains(id) || i.related.contains(id))
                .collect();

            if !dependents.is_empty() {
                errors.push(format!(
                    "Issue '{}' is referenced by {} other issue(s). Use --force to delete anyway.",
                    id,
                    dependents.len()
                ));
                continue;
            }
        }

        store::delete_issue(&path, id)?;
        deleted.push((id.clone(), issue.title));
    }

    if options.json {
        let json = serde_json::json!({
            "deleted": deleted.iter().map(|(id, _)| id).collect::<Vec<_>>(),
            "errors": errors,
        });
        println!("{}", serde_json::to_string_pretty(&json)?);
    } else {
        for (id, title) in &deleted {
            println!("Deleted: {} - {}", id, title);
        }
        for error in &errors {
            eprintln!("Error: {}", error);
        }
    }

    if !errors.is_empty() && deleted.is_empty() {
        anyhow::bail!("No issues were deleted");
    }

    Ok(())
}

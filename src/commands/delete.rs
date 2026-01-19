use crate::store;
use anyhow::Result;

pub struct DeleteOptions {
    pub id: String,
    pub force: bool,
    pub json: bool,
}

/// Delete an issue
pub fn run(options: DeleteOptions) -> Result<()> {
    let path = store::issues_path()?;

    // Check if issue exists
    let issue = store::load_one(&path, &options.id)?
        .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", options.id))?;

    // Check for children
    let children = store::load_filtered(&path, &format!(r#""pa":"{}""#, options.id))?;
    if !children.is_empty() && !options.force {
        anyhow::bail!(
            "Issue '{}' has {} child issue(s). Use --force to delete anyway.",
            options.id,
            children.len()
        );
    }

    // Check for issues that depend on this one
    let dependents = store::load_all(&path)?
        .into_iter()
        .filter(|i| i.blocked_by.contains(&options.id) || i.related.contains(&options.id))
        .collect::<Vec<_>>();

    if !dependents.is_empty() && !options.force {
        anyhow::bail!(
            "Issue '{}' is referenced by {} other issue(s). Use --force to delete anyway.",
            options.id,
            dependents.len()
        );
    }

    store::delete_issue(&path, &options.id)?;

    if options.json {
        let json = serde_json::json!({
            "deleted": options.id,
            "title": issue.title,
        });
        println!("{}", serde_json::to_string_pretty(&json)?);
    } else {
        println!("Deleted: {} - {}", options.id, issue.title);
    }

    Ok(())
}

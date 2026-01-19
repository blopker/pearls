use crate::issue::Status;
use crate::output::{format_issue_line, output_issue_json};
use crate::store;
use anyhow::Result;

pub struct ReopenOptions {
    pub id: String,
    pub json: bool,
}

/// Reopen a closed issue
pub fn run(options: ReopenOptions) -> Result<()> {
    let path = store::issues_path()?;

    let mut issue = store::load_one(&path, &options.id)?
        .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", options.id))?;

    if issue.status != Status::Closed {
        anyhow::bail!("Issue '{}' is not closed", options.id);
    }

    issue.reopen();
    store::update_issue(&path, &issue)?;

    if options.json {
        println!("{}", output_issue_json(&issue));
    } else {
        println!("Reopened: {}", format_issue_line(&issue));
    }

    Ok(())
}

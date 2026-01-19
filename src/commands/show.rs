use crate::output::{format_issue_detail, output_issue_json};
use crate::store;
use anyhow::Result;

pub struct ShowOptions {
    pub id: String,
    pub json: bool,
}

/// Show details of a single issue
pub fn run(options: ShowOptions) -> Result<()> {
    let path = store::issues_path()?;

    let issue = store::load_one(&path, &options.id)?
        .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", options.id))?;

    if options.json {
        println!("{}", output_issue_json(&issue));
    } else {
        println!("{}", format_issue_detail(&issue));
    }

    Ok(())
}

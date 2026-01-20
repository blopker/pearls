use crate::issue::Issue;
use crate::output::{format_issue_line, output_issues_json};
use crate::store;
use anyhow::Result;

#[derive(Default)]
pub struct SearchOptions {
    pub query: String,
    pub json: bool,
}

/// Search issues by title and description
pub fn run(options: SearchOptions) -> Result<()> {
    let path = store::issues_path()?;
    let all_issues = store::load_all(&path)?;

    let query_lower = options.query.to_lowercase();
    let matches: Vec<Issue> = all_issues
        .into_iter()
        .filter(|issue| {
            issue.title.to_lowercase().contains(&query_lower)
                || issue
                    .description
                    .as_ref()
                    .map(|d| d.to_lowercase().contains(&query_lower))
                    .unwrap_or(false)
        })
        .collect();

    output_issues(&matches, options.json);

    Ok(())
}

fn output_issues(issues: &[Issue], json: bool) {
    if json {
        println!("{}", output_issues_json(issues));
    } else if issues.is_empty() {
        println!("No matching issues found.");
    } else {
        for issue in issues {
            println!("{}", format_issue_line(issue));
        }
        println!("\n{} issue(s) found", issues.len());
    }
}

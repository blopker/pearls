use crate::issue::Issue;
use crate::output::{format_issue_line, output_issues_json};
use crate::ready::compute_ready_optimized;
use crate::store;
use anyhow::Result;

pub struct ReadyOptions {
    pub limit: usize,
    pub priority: Option<u8>,
    pub assignee: Option<String>,
    pub json: bool,
}

impl Default for ReadyOptions {
    fn default() -> Self {
        Self {
            limit: 10,
            priority: None,
            assignee: None,
            json: false,
        }
    }
}

/// Show issues that are ready to work on (open, not blocked)
pub fn run(options: ReadyOptions) -> Result<()> {
    let path = store::issues_path()?;

    let mut ready = compute_ready_optimized(&path)?;

    // Apply additional filters
    if let Some(priority) = options.priority {
        ready.retain(|i| i.priority == priority);
    }

    if let Some(ref assignee) = options.assignee {
        ready.retain(|i| i.assignee.as_ref() == Some(assignee));
    }

    // Sort by priority (ascending), then by created_at (descending)
    ready.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| b.created_at.cmp(&a.created_at))
    });

    // Apply limit
    ready.truncate(options.limit);

    output_issues(&ready, options.json);

    Ok(())
}

fn output_issues(issues: &[Issue], json: bool) {
    if json {
        println!("{}", output_issues_json(issues));
    } else if issues.is_empty() {
        println!("No ready issues found.");
    } else {
        println!("Ready to work on:\n");
        for issue in issues {
            println!("{}", format_issue_line(issue));
        }
        println!("\n{} issue(s)", issues.len());
    }
}

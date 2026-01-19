use crate::issue::Issue;
use crate::output::{format_issue_line, output_issues_json};
use crate::ready::compute_blocked_optimized;
use crate::store;
use anyhow::Result;

pub struct BlockedOptions {
    pub json: bool,
}

impl Default for BlockedOptions {
    fn default() -> Self {
        Self { json: false }
    }
}

/// Show issues that are blocked
pub fn run(options: BlockedOptions) -> Result<()> {
    let path = store::issues_path()?;

    let mut blocked = compute_blocked_optimized(&path)?;

    // Sort by priority (ascending), then by created_at (descending)
    blocked.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| b.created_at.cmp(&a.created_at))
    });

    output_issues(&blocked, options.json);

    Ok(())
}

fn output_issues(issues: &[Issue], json: bool) {
    if json {
        println!("{}", output_issues_json(issues));
    } else if issues.is_empty() {
        println!("No blocked issues.");
    } else {
        println!("Blocked issues:\n");
        for issue in issues {
            println!("{}", format_issue_line(issue));
            // Show what's blocking this issue
            if !issue.blocked_by.is_empty() {
                println!("  blocked by: {}", issue.blocked_by.join(", "));
            }
        }
        println!("\n{} blocked issue(s)", issues.len());
    }
}

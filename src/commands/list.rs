use crate::filter::FilterPatterns;
use crate::issue::{Issue, IssueType, Status};
use crate::output::{format_issue_line, output_issues_json};
use crate::store;
use anyhow::Result;

pub struct ListOptions {
    pub status: Option<Status>,
    pub priority: Option<u8>,
    pub issue_type: Option<IssueType>,
    pub assignee: Option<String>,
    pub label: Option<String>,
    pub parent: Option<String>,
    pub roots: bool,
    pub json: bool,
}

impl Default for ListOptions {
    fn default() -> Self {
        Self {
            status: None,
            priority: None,
            issue_type: None,
            assignee: None,
            label: None,
            parent: None,
            roots: false,
            json: false,
        }
    }
}

/// List issues with optional filters
pub fn run(options: ListOptions) -> Result<()> {
    let path = store::issues_path()?;

    // Build filter patterns
    let mut patterns: Vec<String> = Vec::new();

    if let Some(status) = options.status {
        patterns.push(FilterPatterns::status(status).to_string());
    }

    if let Some(priority) = options.priority {
        patterns.push(FilterPatterns::priority(priority));
    }

    if let Some(issue_type) = options.issue_type {
        patterns.push(FilterPatterns::issue_type(issue_type).to_string());
    }

    if let Some(ref assignee) = options.assignee {
        patterns.push(FilterPatterns::assignee(assignee));
    }

    if let Some(ref parent) = options.parent {
        patterns.push(FilterPatterns::parent(parent));
    }

    if options.roots {
        patterns.push(FilterPatterns::roots().to_string());
    }

    // Load issues with filters
    let pattern_refs: Vec<&str> = patterns.iter().map(|s| s.as_str()).collect();
    let mut issues = store::load_filtered_multi(&path, &pattern_refs)?;

    // Post-filter by label (can't efficiently pre-filter)
    if let Some(ref label) = options.label {
        issues.retain(|i| i.has_label(label));
    }

    // Sort by priority (ascending), then by created_at (descending)
    issues.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| b.created_at.cmp(&a.created_at))
    });

    output_issues(&issues, options.json);

    Ok(())
}

fn output_issues(issues: &[Issue], json: bool) {
    if json {
        println!("{}", output_issues_json(issues));
    } else if issues.is_empty() {
        println!("No issues found.");
    } else {
        for issue in issues {
            println!("{}", format_issue_line(issue));
        }
        println!("\n{} issue(s)", issues.len());
    }
}

use crate::issue::{IssueType, Status};
use crate::output::{format_issue_line, output_issue_json};
use crate::store;
use anyhow::Result;

pub struct UpdateOptions {
    pub id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<Status>,
    pub priority: Option<u8>,
    pub issue_type: Option<IssueType>,
    pub assignee: Option<String>,
    pub clear_assignee: bool,
    pub parent: Option<String>,
    pub clear_parent: bool,
    pub json: bool,
}

impl Default for UpdateOptions {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: None,
            description: None,
            status: None,
            priority: None,
            issue_type: None,
            assignee: None,
            clear_assignee: false,
            parent: None,
            clear_parent: false,
            json: false,
        }
    }
}

/// Update an existing issue
pub fn run(options: UpdateOptions) -> Result<()> {
    let path = store::issues_path()?;

    let mut issue = store::load_one(&path, &options.id)?
        .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", options.id))?;

    let mut changed = false;

    if let Some(title) = options.title {
        issue.title = title;
        changed = true;
    }

    if let Some(description) = options.description {
        issue.description = Some(description);
        changed = true;
    }

    if let Some(status) = options.status {
        if status == Status::Closed && issue.status != Status::Closed {
            issue.close();
        } else if status != Status::Closed && issue.status == Status::Closed {
            issue.reopen();
            issue.status = status;
        } else {
            issue.status = status;
        }
        changed = true;
    }

    if let Some(priority) = options.priority {
        issue.priority = priority;
        changed = true;
    }

    if let Some(issue_type) = options.issue_type {
        issue.issue_type = issue_type;
        changed = true;
    }

    if let Some(assignee) = options.assignee {
        issue.assignee = Some(assignee);
        changed = true;
    }

    if options.clear_assignee {
        issue.assignee = None;
        changed = true;
    }

    if let Some(parent) = options.parent {
        // Validate parent exists
        if !store::exists(&path, &parent)? {
            anyhow::bail!("Parent issue '{}' not found", parent);
        }
        issue.parent = Some(parent);
        changed = true;
    }

    if options.clear_parent {
        issue.parent = None;
        changed = true;
    }

    if changed {
        issue.touch();
        store::update_issue(&path, &issue)?;

        if options.json {
            println!("{}", output_issue_json(&issue));
        } else {
            println!("Updated: {}", format_issue_line(&issue));
        }
    } else {
        if options.json {
            println!("{}", output_issue_json(&issue));
        } else {
            println!("No changes made.");
        }
    }

    Ok(())
}

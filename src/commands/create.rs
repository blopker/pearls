use crate::id::generate_id;
use crate::issue::{Issue, IssueType, Status};
use crate::output::{format_issue_line, output_issue_json};
use crate::store;
use anyhow::Result;
use chrono::Utc;

pub struct CreateOptions {
    pub title: String,
    pub description: Option<String>,
    pub priority: u8,
    pub issue_type: IssueType,
    pub assignee: Option<String>,
    pub labels: Vec<String>,
    pub parent: Option<String>,
    pub blocked_by: Vec<String>,
    pub json: bool,
}

impl Default for CreateOptions {
    fn default() -> Self {
        Self {
            title: String::new(),
            description: None,
            priority: 2,
            issue_type: IssueType::Task,
            assignee: None,
            labels: Vec::new(),
            parent: None,
            blocked_by: Vec::new(),
            json: false,
        }
    }
}

/// Create a new issue
pub fn run(options: CreateOptions) -> Result<()> {
    let path = store::issues_path()?;
    let now = Utc::now();
    let id = generate_id(&options.title, &now);

    // Validate parent exists if specified
    if let Some(ref parent_id) = options.parent {
        if !store::exists(&path, parent_id)? {
            anyhow::bail!("Parent issue '{}' not found", parent_id);
        }
    }

    // Validate blockers exist if specified
    for blocker_id in &options.blocked_by {
        if !store::exists(&path, blocker_id)? {
            anyhow::bail!("Blocker issue '{}' not found", blocker_id);
        }
    }

    let mut issue = Issue::new(id, options.title);
    issue.description = options.description;
    issue.priority = options.priority;
    issue.issue_type = options.issue_type;
    issue.assignee = options.assignee;
    issue.labels = options.labels;
    issue.parent = options.parent;
    issue.blocked_by = options.blocked_by;
    issue.status = Status::Open;
    issue.created_at = now;
    issue.updated_at = now;

    store::add_issue(&path, &issue)?;

    if options.json {
        println!("{}", output_issue_json(&issue));
    } else {
        println!("Created: {}", format_issue_line(&issue));
    }

    Ok(())
}

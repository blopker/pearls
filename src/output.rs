use crate::issue::{Issue, IssueType, Status};
use colored::Colorize;

/// Format an issue for single-line list output
pub fn format_issue_line(issue: &Issue) -> String {
    let status_badge = format_status_badge(issue.status);
    let priority_badge = format_priority_badge(issue.priority);
    let type_badge = format_type_badge(issue.issue_type);

    format!(
        "{} {} {} {} {}",
        issue.id.cyan(),
        status_badge,
        priority_badge,
        type_badge,
        issue.title
    )
}

/// Format an issue for detailed view
pub fn format_issue_detail(issue: &Issue) -> String {
    let mut lines = Vec::new();

    lines.push(format!("{}: {}", "ID".bold(), issue.id.cyan()));
    lines.push(format!("{}: {}", "Title".bold(), issue.title));
    lines.push(format!(
        "{}: {}",
        "Status".bold(),
        format_status_colored(issue.status)
    ));
    lines.push(format!(
        "{}: {}",
        "Priority".bold(),
        format_priority_colored(issue.priority)
    ));
    lines.push(format!(
        "{}: {}",
        "Type".bold(),
        format_type_colored(issue.issue_type)
    ));

    if let Some(ref parent) = issue.parent {
        lines.push(format!("{}: {}", "Parent".bold(), parent.cyan()));
    }

    if let Some(ref assignee) = issue.assignee {
        lines.push(format!("{}: {}", "Assignee".bold(), assignee));
    }

    if !issue.labels.is_empty() {
        lines.push(format!(
            "{}: {}",
            "Labels".bold(),
            issue.labels.join(", ").magenta()
        ));
    }

    if let Some(ref description) = issue.description {
        lines.push(format!("{}: {}", "Description".bold(), description));
    }

    lines.push(format!("{}: {}", "Created".bold(), issue.created_at));
    lines.push(format!("{}: {}", "Updated".bold(), issue.updated_at));

    if let Some(closed_at) = issue.closed_at {
        lines.push(format!("{}: {}", "Closed".bold(), closed_at));
    }

    if !issue.blocked_by.is_empty() {
        lines.push(format!(
            "{}: {}",
            "Blocked by".bold(),
            issue.blocked_by.join(", ").red()
        ));
    }

    if !issue.related.is_empty() {
        lines.push(format!(
            "{}: {}",
            "Related".bold(),
            issue.related.join(", ").blue()
        ));
    }

    lines.join("\n")
}

/// Format status as a colored badge
pub fn format_status_badge(status: Status) -> String {
    match status {
        Status::Open => "[open]".green().to_string(),
        Status::InProgress => "[in_progress]".yellow().to_string(),
        Status::Closed => "[closed]".dimmed().to_string(),
    }
}

/// Format status with color
pub fn format_status_colored(status: Status) -> String {
    match status {
        Status::Open => "open".green().to_string(),
        Status::InProgress => "in_progress".yellow().to_string(),
        Status::Closed => "closed".dimmed().to_string(),
    }
}

/// Format priority as a colored badge
pub fn format_priority_badge(priority: u8) -> String {
    match priority {
        0 => "[P0]".red().bold().to_string(),
        1 => "[P1]".red().to_string(),
        2 => "[P2]".yellow().to_string(),
        3 => "[P3]".blue().to_string(),
        4 => "[P4]".dimmed().to_string(),
        _ => format!("[P{}]", priority).to_string(),
    }
}

/// Format priority with color
pub fn format_priority_colored(priority: u8) -> String {
    match priority {
        0 => "P0 (critical)".red().bold().to_string(),
        1 => "P1 (high)".red().to_string(),
        2 => "P2 (medium)".yellow().to_string(),
        3 => "P3 (low)".blue().to_string(),
        4 => "P4 (backlog)".dimmed().to_string(),
        _ => format!("P{}", priority),
    }
}

/// Format issue type as a colored badge
pub fn format_type_badge(issue_type: IssueType) -> String {
    match issue_type {
        IssueType::Bug => "[bug]".red().to_string(),
        IssueType::Feature => "[feature]".green().to_string(),
        IssueType::Task => "[task]".blue().to_string(),
        IssueType::Epic => "[epic]".magenta().bold().to_string(),
    }
}

/// Format issue type with color
pub fn format_type_colored(issue_type: IssueType) -> String {
    match issue_type {
        IssueType::Bug => "bug".red().to_string(),
        IssueType::Feature => "feature".green().to_string(),
        IssueType::Task => "task".blue().to_string(),
        IssueType::Epic => "epic".magenta().bold().to_string(),
    }
}

/// Output a list of issues as JSON
pub fn output_issues_json(issues: &[Issue]) -> String {
    serde_json::to_string_pretty(issues).unwrap_or_else(|_| "[]".to_string())
}

/// Output a list of issue references as JSON (just IDs)
pub fn output_issue_refs_json(issues: &[&Issue]) -> String {
    let refs: Vec<&str> = issues.iter().map(|i| i.id.as_str()).collect();
    serde_json::to_string_pretty(&refs).unwrap_or_else(|_| "[]".to_string())
}

/// Output a single issue as JSON
pub fn output_issue_json(issue: &Issue) -> String {
    serde_json::to_string_pretty(issue).unwrap_or_else(|_| "{}".to_string())
}

/// Format a dependency tree
pub fn format_dependency_tree(issue: &Issue, all_issues: &[Issue], depth: usize) -> String {
    let indent = "  ".repeat(depth);
    let mut lines = vec![format!(
        "{}{} {}",
        indent,
        issue.id.cyan(),
        issue.title
    )];

    // Find children (issues that have this as parent)
    let children: Vec<&Issue> = all_issues
        .iter()
        .filter(|i| i.parent.as_ref() == Some(&issue.id))
        .collect();

    for child in children {
        lines.push(format_dependency_tree(child, all_issues, depth + 1));
    }

    lines.join("\n")
}

/// Statistics output
pub struct Stats {
    pub total: usize,
    pub open: usize,
    pub in_progress: usize,
    pub closed: usize,
    pub by_priority: [usize; 5],
    pub by_type: [usize; 4], // bug, feature, task, epic
    pub ready: usize,
    pub blocked: usize,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            total: 0,
            open: 0,
            in_progress: 0,
            closed: 0,
            by_priority: [0; 5],
            by_type: [0; 4],
            ready: 0,
            blocked: 0,
        }
    }
}

impl Default for Stats {
    fn default() -> Self {
        Self::new()
    }
}

pub fn format_stats(stats: &Stats) -> String {
    let mut lines = Vec::new();

    lines.push(format!("{}: {}", "Issues".bold(), stats.total));
    lines.push(format!(
        "  {}: {}",
        "Open".green(),
        stats.open
    ));
    lines.push(format!(
        "  {}: {}",
        "In Progress".yellow(),
        stats.in_progress
    ));
    lines.push(format!(
        "  {}: {}",
        "Closed".dimmed(),
        stats.closed
    ));

    lines.push(String::new());
    lines.push(format!("{}:", "By Priority".bold()));
    lines.push(format!(
        "  P0: {}  P1: {}  P2: {}  P3: {}  P4: {}",
        stats.by_priority[0],
        stats.by_priority[1],
        stats.by_priority[2],
        stats.by_priority[3],
        stats.by_priority[4]
    ));

    lines.push(String::new());
    lines.push(format!("{}:", "By Type".bold()));
    lines.push(format!(
        "  bug: {}  feature: {}  task: {}  epic: {}",
        stats.by_type[0], stats.by_type[1], stats.by_type[2], stats.by_type[3]
    ));

    lines.push(String::new());
    lines.push(format!(
        "{}: {}",
        "Ready to work".green().bold(),
        stats.ready
    ));
    lines.push(format!(
        "{}: {}",
        "Blocked".red(),
        stats.blocked
    ));

    lines.join("\n")
}

pub fn format_stats_json(stats: &Stats) -> String {
    serde_json::json!({
        "total": stats.total,
        "open": stats.open,
        "in_progress": stats.in_progress,
        "closed": stats.closed,
        "by_priority": {
            "p0": stats.by_priority[0],
            "p1": stats.by_priority[1],
            "p2": stats.by_priority[2],
            "p3": stats.by_priority[3],
            "p4": stats.by_priority[4],
        },
        "by_type": {
            "bug": stats.by_type[0],
            "feature": stats.by_type[1],
            "task": stats.by_type[2],
            "epic": stats.by_type[3],
        },
        "ready": stats.ready,
        "blocked": stats.blocked,
    })
    .to_string()
}

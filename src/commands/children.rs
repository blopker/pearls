use crate::filter::FilterPatterns;
use crate::issue::Issue;
use crate::output::{format_dependency_tree, format_issue_line, output_issues_json};
use crate::store;
use anyhow::Result;
use colored::Colorize;

pub struct ChildrenOptions {
    pub id: String,
    pub recursive: bool,
    pub json: bool,
}

/// Show children of an issue
pub fn run(options: ChildrenOptions) -> Result<()> {
    let path = store::issues_path()?;

    // Verify parent exists
    let parent = store::load_one(&path, &options.id)?
        .ok_or_else(|| anyhow::anyhow!("Issue '{}' not found", options.id))?;

    if options.recursive {
        // Need to load all issues for recursive tree
        let all_issues = store::load_all(&path)?;
        output_tree(&parent, &all_issues, options.json);
    } else {
        // Direct children only - use efficient filtering
        let children = store::load_filtered(&path, &FilterPatterns::parent(&options.id))?;
        output_children(&options.id, &children, options.json);
    }

    Ok(())
}

fn output_children(parent_id: &str, children: &[Issue], json: bool) {
    if json {
        println!("{}", output_issues_json(children));
    } else if children.is_empty() {
        println!("No children found for {}.", parent_id);
    } else {
        println!("Children of {}:\n", parent_id.cyan());
        for child in children {
            println!("{}", format_issue_line(child));
        }
        println!("\n{} child issue(s)", children.len());
    }
}

fn output_tree(parent: &Issue, all_issues: &[Issue], json: bool) {
    if json {
        // For JSON output, we'll create a nested structure
        let tree = build_tree(parent, all_issues);
        println!("{}", serde_json::to_string_pretty(&tree).unwrap_or_default());
    } else {
        println!("{}", format_dependency_tree(parent, all_issues, 0));
    }
}

fn build_tree(issue: &Issue, all_issues: &[Issue]) -> serde_json::Value {
    let children: Vec<serde_json::Value> = all_issues
        .iter()
        .filter(|i| i.parent.as_ref() == Some(&issue.id))
        .map(|child| build_tree(child, all_issues))
        .collect();

    serde_json::json!({
        "id": issue.id,
        "title": issue.title,
        "status": issue.status.as_str(),
        "priority": issue.priority,
        "type": issue.issue_type.as_str(),
        "children": children,
    })
}

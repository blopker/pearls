use crate::filter::FilterPatterns;
use crate::issue::{Issue, Status};
use crate::store;
use anyhow::Result;
use std::collections::HashSet;
use std::path::Path;

/// Compute issues that are ready to work on.
///
/// An issue is "ready" if:
/// 1. It is open (not in_progress or closed)
/// 2. All issues in its blocked_by list are closed
pub fn compute_ready(issues: &[Issue]) -> Vec<&Issue> {
    // Build a set of IDs for non-closed issues (these are "blocking")
    let active: HashSet<&str> = issues
        .iter()
        .filter(|i| i.status != Status::Closed)
        .map(|i| i.id.as_str())
        .collect();

    // Find open issues where all blockers are closed (not in active set)
    issues
        .iter()
        .filter(|i| i.status == Status::Open)
        .filter(|i| i.blocked_by.iter().all(|b| !active.contains(b.as_str())))
        .collect()
}

/// Optimized ready computation using pre-filtering
///
/// This version reads the file twice with substring filtering to minimize JSON parsing:
/// 1. First pass: get IDs of all non-closed issues
/// 2. Second pass: get open issues and filter to those with no active blockers
pub fn compute_ready_optimized(path: &Path) -> Result<Vec<Issue>> {
    // Phase 1: Get IDs of all non-closed issues (open + in_progress)
    let mut active: HashSet<String> = HashSet::new();

    for issue in store::load_filtered(path, FilterPatterns::status_open())? {
        active.insert(issue.id);
    }
    for issue in store::load_filtered(path, FilterPatterns::status_in_progress())? {
        active.insert(issue.id);
    }

    // Phase 2: Get open issues and filter to those with no active blockers
    let open = store::load_filtered(path, FilterPatterns::status_open())?;

    let ready: Vec<Issue> = open
        .into_iter()
        .filter(|i| i.blocked_by.iter().all(|b| !active.contains(b)))
        .collect();

    Ok(ready)
}

/// Compute issues that are blocked.
///
/// An issue is "blocked" if:
/// 1. It is open (not in_progress or closed)
/// 2. At least one issue in its blocked_by list is not closed
pub fn compute_blocked(issues: &[Issue]) -> Vec<&Issue> {
    // Build a set of IDs for non-closed issues (these are "blocking")
    let active: HashSet<&str> = issues
        .iter()
        .filter(|i| i.status != Status::Closed)
        .map(|i| i.id.as_str())
        .collect();

    // Find open issues where at least one blocker is active
    issues
        .iter()
        .filter(|i| i.status == Status::Open)
        .filter(|i| i.blocked_by.iter().any(|b| active.contains(b.as_str())))
        .collect()
}

/// Optimized blocked computation using pre-filtering
pub fn compute_blocked_optimized(path: &Path) -> Result<Vec<Issue>> {
    // Phase 1: Get IDs of all non-closed issues
    let mut active: HashSet<String> = HashSet::new();

    for issue in store::load_filtered(path, FilterPatterns::status_open())? {
        active.insert(issue.id);
    }
    for issue in store::load_filtered(path, FilterPatterns::status_in_progress())? {
        active.insert(issue.id);
    }

    // Phase 2: Get open issues and filter to those with at least one active blocker
    let open = store::load_filtered(path, FilterPatterns::status_open())?;

    let blocked: Vec<Issue> = open
        .into_iter()
        .filter(|i| i.blocked_by.iter().any(|b| active.contains(b)))
        .collect();

    Ok(blocked)
}

/// Get the blocking chain for an issue (recursive)
pub fn get_blockers<'a>(issues: &'a [Issue], id: &str) -> Vec<&'a Issue> {
    let issue_map: std::collections::HashMap<&str, &Issue> =
        issues.iter().map(|i| (i.id.as_str(), i)).collect();

    let mut blockers = Vec::new();
    let mut visited = HashSet::new();
    collect_blockers(&issue_map, id, &mut blockers, &mut visited);
    blockers
}

fn collect_blockers<'a>(
    issue_map: &std::collections::HashMap<&str, &'a Issue>,
    id: &str,
    blockers: &mut Vec<&'a Issue>,
    visited: &mut HashSet<String>,
) {
    if visited.contains(id) {
        return; // Avoid cycles
    }
    visited.insert(id.to_string());

    if let Some(issue) = issue_map.get(id) {
        for blocker_id in &issue.blocked_by {
            if let Some(blocker) = issue_map.get(blocker_id.as_str()) {
                if blocker.status != Status::Closed {
                    blockers.push(blocker);
                    collect_blockers(issue_map, blocker_id, blockers, visited);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_issues() -> Vec<Issue> {
        let mut issues = vec![
            Issue::new("pl-aaaaaa".to_string(), "Issue A".to_string()),
            Issue::new("pl-bbbbbb".to_string(), "Issue B".to_string()),
            Issue::new("pl-cccccc".to_string(), "Issue C".to_string()),
        ];

        // B is blocked by A
        issues[1].blocked_by.push("pl-aaaaaa".to_string());

        // C is blocked by B
        issues[2].blocked_by.push("pl-bbbbbb".to_string());

        issues
    }

    #[test]
    fn test_compute_ready_no_blockers() {
        let mut issues = create_test_issues();
        issues[1].blocked_by.clear();
        issues[2].blocked_by.clear();

        let ready = compute_ready(&issues);
        assert_eq!(ready.len(), 3);
    }

    #[test]
    fn test_compute_ready_with_blockers() {
        let issues = create_test_issues();
        let ready = compute_ready(&issues);

        // Only A is ready (no blockers)
        assert_eq!(ready.len(), 1);
        assert_eq!(ready[0].id, "pl-aaaaaa");
    }

    #[test]
    fn test_compute_ready_closed_blocker() {
        let mut issues = create_test_issues();
        // Close issue A
        issues[0].close();

        let ready = compute_ready(&issues);

        // A is closed, B's blocker is resolved, so B is ready
        // C is still blocked by B
        assert_eq!(ready.len(), 1);
        assert_eq!(ready[0].id, "pl-bbbbbb");
    }

    #[test]
    fn test_compute_blocked() {
        let issues = create_test_issues();
        let blocked = compute_blocked(&issues);

        // B and C are blocked
        assert_eq!(blocked.len(), 2);
    }

    #[test]
    fn test_get_blockers() {
        let issues = create_test_issues();
        let blockers = get_blockers(&issues, "pl-cccccc");

        // C is blocked by B, which is blocked by A
        assert_eq!(blockers.len(), 2);
    }
}

use crate::filter::line_contains;
use crate::issue::{Issue, Status};
use crate::store;
use anyhow::Result;
use std::collections::BinaryHeap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const MAX_COMPLETIONS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompletionFormat {
    #[default]
    Bash,
    Zsh,
    Fish,
}

impl FromStr for CompletionFormat {
    type Err = ();

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "bash" => Ok(Self::Bash),
            "zsh" => Ok(Self::Zsh),
            "fish" => Ok(Self::Fish),
            _ => Err(()),
        }
    }
}

/// Filter for which issues to show in completions
#[derive(Debug, Clone, Default)]
pub struct StatusFilter {
    /// Only show issues with these statuses (if non-empty)
    pub only: Vec<Status>,
    /// Exclude issues with these statuses
    pub exclude: Vec<Status>,
}

impl StatusFilter {
    pub fn parse_only(s: &str) -> Self {
        let only: Vec<Status> = s
            .split(',')
            .filter_map(|p| Status::parse(p.trim()))
            .collect();
        Self {
            only,
            exclude: Vec::new(),
        }
    }

    pub fn parse_exclude(s: &str) -> Self {
        let exclude: Vec<Status> = s
            .split(',')
            .filter_map(|p| Status::parse(p.trim()))
            .collect();
        Self {
            only: Vec::new(),
            exclude,
        }
    }

    /// Convert to line-level patterns for fast string matching
    pub fn to_line_patterns(&self) -> LinePatterns {
        // JSON patterns: "s":"o" (open), "s":"i" (in_progress), "s":"c" (closed)
        let only_patterns: Vec<&'static str> = self.only.iter().map(|s| s.json_pattern()).collect();
        let exclude_patterns: Vec<&'static str> = self.exclude.iter().map(|s| s.json_pattern()).collect();
        LinePatterns {
            only: only_patterns,
            exclude: exclude_patterns,
        }
    }
}

/// Patterns for fast line-level status filtering
pub struct LinePatterns {
    only: Vec<&'static str>,
    exclude: Vec<&'static str>,
}

impl LinePatterns {
    pub fn matches_line(&self, line: &str) -> bool {
        // If we have "only" patterns, line must contain at least one
        if !self.only.is_empty() && !self.only.iter().any(|p| line.contains(p)) {
            return false;
        }
        // Line must not contain any excluded patterns
        if self.exclude.iter().any(|p| line.contains(p)) {
            return false;
        }
        true
    }
}

pub struct CompleteOptions {
    pub partial: String,
    pub format: CompletionFormat,
    pub filter: StatusFilter,
}

/// A scored issue for the priority queue
struct ScoredIssue {
    score: u32,
    updated_at: chrono::DateTime<chrono::Utc>,
    issue: Issue,
}

impl PartialEq for ScoredIssue {
    fn eq(&self, other: &Self) -> bool {
        self.score == other.score && self.updated_at == other.updated_at
    }
}

impl Eq for ScoredIssue {}

impl Ord for ScoredIssue {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Min-heap: lower scores should be at the top (to be evicted first)
        other.score.cmp(&self.score)
            .then_with(|| other.updated_at.cmp(&self.updated_at))
    }
}

impl PartialOrd for ScoredIssue {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Generate ID completions for shell tab-completion
/// Uses streaming with line-level filtering to avoid parsing all JSON
pub fn run(options: CompleteOptions) -> Result<()> {
    let path = match store::issues_path() {
        Ok(p) => p,
        Err(_) => return Ok(()), // Silently return empty completions if not in a repo
    };

    if !path.exists() {
        return Ok(());
    }

    let file = File::open(&path).ok();
    let Some(file) = file else {
        return Ok(());
    };

    let reader = BufReader::new(file);
    let partial_lower = options.partial.to_lowercase();

    // Build status patterns for line-level filtering
    let status_patterns = options.filter.to_line_patterns();

    // Use a min-heap bounded to MAX_COMPLETIONS
    // We keep the lowest-scoring items at the top so we can efficiently evict them
    let mut heap: BinaryHeap<ScoredIssue> = BinaryHeap::with_capacity(MAX_COMPLETIONS + 1);
    let mut min_score_in_heap: u32 = 0;

    for line_result in reader.lines() {
        let Ok(line) = line_result else { continue };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        // Quick line-level status filter (before JSON parsing)
        if !status_patterns.matches_line(line) {
            continue;
        }

        // Quick line-level search filter (before JSON parsing)
        // If user typed something, check if line contains it
        if !partial_lower.is_empty() && !line_contains(&line.to_lowercase(), &partial_lower) {
            continue;
        }

        // Now parse JSON only for lines that passed filters
        let Ok(issue) = serde_json::from_str::<Issue>(line) else {
            continue;
        };

        let score = score_match(&issue, &partial_lower);
        if score == 0 {
            continue;
        }

        // Only add to heap if score beats current minimum (or heap not full)
        if heap.len() < MAX_COMPLETIONS || score > min_score_in_heap {
            let updated_at = issue.updated_at;
            heap.push(ScoredIssue { score, updated_at, issue });

            // Evict lowest scorer if over capacity
            if heap.len() > MAX_COMPLETIONS {
                heap.pop();
            }

            // Update min score threshold
            if heap.len() == MAX_COMPLETIONS {
                if let Some(min) = heap.peek() {
                    min_score_in_heap = min.score;
                }
            }
        }
    }

    // Extract and sort results (highest score first)
    let mut results: Vec<ScoredIssue> = heap.into_vec();
    results.sort_by(|a, b| {
        b.score.cmp(&a.score)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
    });

    for scored in results {
        print_completion(&scored.issue, options.format);
    }

    Ok(())
}

/// Score how well an issue matches the partial input
/// Higher score = better match
fn score_match(issue: &Issue, partial_lower: &str) -> u32 {
    if partial_lower.is_empty() {
        // No input - return all issues with base score based on status
        return match issue.status {
            crate::issue::Status::InProgress => 100,
            crate::issue::Status::Open => 50,
            crate::issue::Status::Closed => 10,
        };
    }

    let mut score = 0u32;
    let id_lower = issue.id.to_lowercase();
    let title_lower = issue.title.to_lowercase();

    // Exact ID prefix match (highest priority)
    if id_lower.starts_with(partial_lower) {
        score += 1000;
    } else if id_lower.contains(partial_lower) {
        score += 500;
    }

    // Title match
    if title_lower.starts_with(partial_lower) {
        score += 300;
    } else if title_lower.contains(partial_lower) {
        score += 200;
    }

    // Word-level matching in title
    let words: Vec<&str> = title_lower.split_whitespace().collect();
    for word in &words {
        if word.starts_with(partial_lower) {
            score += 100;
            break;
        }
    }

    // Description match (lower priority)
    if let Some(desc) = &issue.description {
        let desc_lower = desc.to_lowercase();
        if desc_lower.contains(partial_lower) {
            score += 50;
        }
    }

    // Boost in_progress issues
    if issue.status == crate::issue::Status::InProgress {
        score = score.saturating_add(20);
    }

    // Boost open issues over closed
    if issue.status == crate::issue::Status::Open {
        score = score.saturating_add(10);
    }

    score
}

/// Print a completion in the appropriate format for the shell
fn print_completion(issue: &Issue, format: CompletionFormat) {
    let desc = format_description(issue);

    match format {
        CompletionFormat::Bash => {
            // Bash uses tab-separated: value\tdescription
            println!("{}\t{}", issue.id, desc);
        }
        CompletionFormat::Zsh => {
            // Zsh uses colon-separated with escaping: value:description
            // Colons in description need to be escaped
            let escaped_desc = desc.replace(':', "\\:");
            println!("{}:{}", issue.id, escaped_desc);
        }
        CompletionFormat::Fish => {
            // Fish uses tab-separated: value\tdescription
            println!("{}\t{}", issue.id, desc);
        }
    }
}

// ANSI color codes
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";
const MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";

/// Format the description shown alongside the completion
fn format_description(issue: &Issue) -> String {
    let (status, status_color) = match issue.status {
        crate::issue::Status::Open => ("open", GREEN),
        crate::issue::Status::InProgress => ("in_progress", YELLOW),
        crate::issue::Status::Closed => ("closed", DIM),
    };

    let (issue_type, type_color) = match issue.issue_type {
        crate::issue::IssueType::Bug => ("bug", RED),
        crate::issue::IssueType::Feature => ("feature", MAGENTA),
        crate::issue::IssueType::Task => ("task", BLUE),
        crate::issue::IssueType::Epic => ("epic", CYAN),
    };

    let priority_color = match issue.priority {
        0 | 1 => RED,
        2 => YELLOW,
        _ => RESET,
    };

    // Truncate title if too long
    let max_title_len = 40;
    let title = if issue.title.len() > max_title_len {
        format!("{}...", &issue.title[..max_title_len - 3])
    } else {
        issue.title.clone()
    };

    format!(
        "{status_color}[{status}]{RESET} {priority_color}[P{priority}]{RESET} {type_color}[{issue_type}]{RESET} {BOLD}{title}{RESET}",
        status = status,
        priority = issue.priority,
        issue_type = issue_type,
        title = title,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_issue(id: &str, title: &str) -> Issue {
        Issue::new(id.to_string(), title.to_string())
    }

    #[test]
    fn test_score_id_prefix() {
        let issue = make_issue("pl-abc123", "Some title");
        assert!(score_match(&issue, "pl-abc") > score_match(&issue, "xyz"));
    }

    #[test]
    fn test_score_title_match() {
        let issue = make_issue("pl-abc123", "Fix login bug");
        assert!(score_match(&issue, "login") > 0);
        assert!(score_match(&issue, "fix") > score_match(&issue, "bug"));
    }

    #[test]
    fn test_empty_partial_returns_all() {
        let issue = make_issue("pl-abc123", "Some title");
        assert!(score_match(&issue, "") > 0);
    }
}

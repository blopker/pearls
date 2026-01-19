use crate::issue::{IssueType, Status};
use memchr::memmem::Finder;

/// Filter patterns for common queries
/// These are designed to match the fixed field order in our JSONL format
pub struct FilterPatterns;

impl FilterPatterns {
    /// Filter pattern for open issues: "s":"o"
    pub fn status_open() -> &'static str {
        r#""s":"o""#
    }

    /// Filter pattern for in_progress issues: "s":"i"
    pub fn status_in_progress() -> &'static str {
        r#""s":"i""#
    }

    /// Filter pattern for closed issues: "s":"c"
    pub fn status_closed() -> &'static str {
        r#""s":"c""#
    }

    /// Filter pattern for a specific status
    pub fn status(status: Status) -> &'static str {
        match status {
            Status::Open => Self::status_open(),
            Status::InProgress => Self::status_in_progress(),
            Status::Closed => Self::status_closed(),
        }
    }

    /// Filter pattern for a specific priority: "p":N,
    pub fn priority(p: u8) -> String {
        format!(r#""p":{},"#, p)
    }

    /// Filter pattern for a specific issue type
    pub fn issue_type(t: IssueType) -> &'static str {
        match t {
            IssueType::Bug => r#""t":"b""#,
            IssueType::Feature => r#""t":"f""#,
            IssueType::Task => r#""t":"t""#,
            IssueType::Epic => r#""t":"e""#,
        }
    }

    /// Filter pattern for a specific ID: "id":"pl-xxx"
    pub fn id(id: &str) -> String {
        format!(r#""id":"{}""#, id)
    }

    /// Filter pattern for children of a parent: "pa":"pl-xxx"
    pub fn parent(parent_id: &str) -> String {
        format!(r#""pa":"{}""#, parent_id)
    }

    /// Filter pattern for root issues (no parent): "pa":null
    pub fn roots() -> &'static str {
        r#""pa":null"#
    }

    /// Filter pattern for a specific assignee: "a":"name"
    pub fn assignee(name: &str) -> String {
        format!(r#""a":"{}""#, name)
    }

    /// Filter pattern for unassigned issues: "a":null
    pub fn unassigned() -> &'static str {
        r#""a":null"#
    }
}

/// A reusable line filter using memchr for SIMD-accelerated searching
pub struct LineFilter {
    finder: Finder<'static>,
    pattern: String,
}

impl LineFilter {
    pub fn new(pattern: String) -> Self {
        // We need to leak the pattern to get a 'static lifetime for the Finder
        // This is acceptable because filters are typically created once per command
        let leaked: &'static str = Box::leak(pattern.clone().into_boxed_str());
        Self {
            finder: Finder::new(leaked),
            pattern,
        }
    }

    pub fn matches(&self, line: &str) -> bool {
        self.finder.find(line.as_bytes()).is_some()
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }
}

/// Simple substring check (for one-off checks, no need for Finder)
#[inline]
pub fn line_contains(line: &str, pattern: &str) -> bool {
    line.contains(pattern)
}

/// Check if a line matches any of the given patterns
pub fn line_matches_any(line: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|p| line.contains(*p))
}

/// Check if a line matches all of the given patterns
pub fn line_matches_all(line: &str, patterns: &[&str]) -> bool {
    patterns.iter().all(|p| line.contains(*p))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_LINE: &str = r#"{"id":"pl-a3f2dd","pa":null,"s":"o","p":1,"t":"b","a":"alice","ti":"Fix bug","de":null,"la":[],"ca":"2025-01-19T10:00:00Z","ua":"2025-01-19T10:00:00Z","xa":null,"bb":[],"re":[]}"#;

    #[test]
    fn test_filter_status() {
        assert!(line_contains(SAMPLE_LINE, FilterPatterns::status_open()));
        assert!(!line_contains(SAMPLE_LINE, FilterPatterns::status_closed()));
    }

    #[test]
    fn test_filter_priority() {
        assert!(line_contains(SAMPLE_LINE, &FilterPatterns::priority(1)));
        assert!(!line_contains(SAMPLE_LINE, &FilterPatterns::priority(2)));
    }

    #[test]
    fn test_filter_type() {
        assert!(line_contains(SAMPLE_LINE, FilterPatterns::issue_type(IssueType::Bug)));
        assert!(!line_contains(SAMPLE_LINE, FilterPatterns::issue_type(IssueType::Feature)));
    }

    #[test]
    fn test_filter_id() {
        assert!(line_contains(SAMPLE_LINE, &FilterPatterns::id("pl-a3f2dd")));
        assert!(!line_contains(SAMPLE_LINE, &FilterPatterns::id("pl-ffffff")));
    }

    #[test]
    fn test_filter_parent() {
        assert!(line_contains(SAMPLE_LINE, FilterPatterns::roots()));

        let child_line = r#"{"id":"pl-b8e1c9","pa":"pl-a3f2dd","s":"o","p":2,"t":"t"}"#;
        assert!(line_contains(child_line, &FilterPatterns::parent("pl-a3f2dd")));
        assert!(!line_contains(child_line, FilterPatterns::roots()));
    }

    #[test]
    fn test_filter_assignee() {
        assert!(line_contains(SAMPLE_LINE, &FilterPatterns::assignee("alice")));
        assert!(!line_contains(SAMPLE_LINE, FilterPatterns::unassigned()));
    }

    #[test]
    fn test_line_filter() {
        let filter = LineFilter::new(FilterPatterns::status_open().to_string());
        assert!(filter.matches(SAMPLE_LINE));
        assert!(!filter.matches(r#"{"s":"c"}"#));
    }

    #[test]
    fn test_line_matches_any() {
        assert!(line_matches_any(SAMPLE_LINE, &[r#""s":"o""#, r#""s":"c""#]));
        assert!(!line_matches_any(SAMPLE_LINE, &[r#""s":"i""#, r#""s":"c""#]));
    }

    #[test]
    fn test_line_matches_all() {
        assert!(line_matches_all(SAMPLE_LINE, &[r#""s":"o""#, r#""t":"b""#]));
        assert!(!line_matches_all(SAMPLE_LINE, &[r#""s":"o""#, r#""t":"f""#]));
    }
}

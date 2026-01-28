use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Issue status - serializes to single char
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    #[serde(rename = "o")]
    Open,
    #[serde(rename = "i")]
    InProgress,
    #[serde(rename = "c")]
    Closed,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::InProgress => "in_progress",
            Status::Closed => "closed",
        }
    }

    /// Returns the JSON pattern for line-level filtering (e.g., `"s":"o"`)
    pub fn json_pattern(&self) -> &'static str {
        match self {
            Status::Open => r#""s":"o""#,
            Status::InProgress => r#""s":"i""#,
            Status::Closed => r#""s":"c""#,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "open" | "o" => Some(Status::Open),
            "in_progress" | "in-progress" | "i" => Some(Status::InProgress),
            "closed" | "c" => Some(Status::Closed),
            _ => None,
        }
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Issue type - serializes to single char
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueType {
    #[serde(rename = "b")]
    Bug,
    #[serde(rename = "f")]
    Feature,
    #[serde(rename = "t")]
    Task,
    #[serde(rename = "e")]
    Epic,
}

impl IssueType {
    pub fn as_str(&self) -> &'static str {
        match self {
            IssueType::Bug => "bug",
            IssueType::Feature => "feature",
            IssueType::Task => "task",
            IssueType::Epic => "epic",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "bug" | "b" => Some(IssueType::Bug),
            "feature" | "f" => Some(IssueType::Feature),
            "task" | "t" => Some(IssueType::Task),
            "epic" | "e" => Some(IssueType::Epic),
            _ => None,
        }
    }
}

impl std::fmt::Display for IssueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Main Issue struct with short-key serialization for filter-friendly JSONL
/// Field order is fixed for substring filtering optimization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,

    #[serde(rename = "pa")]
    pub parent: Option<String>,

    #[serde(rename = "s")]
    pub status: Status,

    #[serde(rename = "p")]
    pub priority: u8,

    #[serde(rename = "t")]
    pub issue_type: IssueType,

    #[serde(rename = "a")]
    pub assignee: Option<String>,

    #[serde(rename = "ti")]
    pub title: String,

    #[serde(rename = "de")]
    pub description: Option<String>,

    #[serde(rename = "la")]
    pub labels: Vec<String>,

    #[serde(rename = "ca")]
    pub created_at: DateTime<Utc>,

    #[serde(rename = "ua")]
    pub updated_at: DateTime<Utc>,

    #[serde(rename = "xa")]
    pub closed_at: Option<DateTime<Utc>>,

    #[serde(rename = "bb")]
    pub blocked_by: Vec<String>,

    #[serde(rename = "re")]
    pub related: Vec<String>,
}

impl Issue {
    pub fn new(id: String, title: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            parent: None,
            status: Status::Open,
            priority: 2,
            issue_type: IssueType::Task,
            assignee: None,
            title,
            description: None,
            labels: Vec::new(),
            created_at: now,
            updated_at: now,
            closed_at: None,
            blocked_by: Vec::new(),
            related: Vec::new(),
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }

    pub fn close(&mut self) {
        self.status = Status::Closed;
        self.closed_at = Some(Utc::now());
        self.touch();
    }

    pub fn reopen(&mut self) {
        self.status = Status::Open;
        self.closed_at = None;
        self.touch();
    }

    pub fn is_blocked_by(&self, id: &str) -> bool {
        self.blocked_by.iter().any(|b| b == id)
    }

    pub fn add_blocker(&mut self, id: String) {
        if !self.is_blocked_by(&id) {
            self.blocked_by.push(id);
            self.touch();
        }
    }

    pub fn remove_blocker(&mut self, id: &str) -> bool {
        let len_before = self.blocked_by.len();
        self.blocked_by.retain(|b| b != id);
        if self.blocked_by.len() != len_before {
            self.touch();
            true
        } else {
            false
        }
    }

    pub fn is_related_to(&self, id: &str) -> bool {
        self.related.iter().any(|r| r == id)
    }

    pub fn add_related(&mut self, id: String) {
        if !self.is_related_to(&id) {
            self.related.push(id);
            self.touch();
        }
    }

    pub fn remove_related(&mut self, id: &str) -> bool {
        let len_before = self.related.len();
        self.related.retain(|r| r != id);
        if self.related.len() != len_before {
            self.touch();
            true
        } else {
            false
        }
    }

    pub fn has_label(&self, label: &str) -> bool {
        self.labels.iter().any(|l| l.eq_ignore_ascii_case(label))
    }

    pub fn add_label(&mut self, label: String) {
        if !self.has_label(&label) {
            self.labels.push(label);
            self.touch();
        }
    }

    pub fn remove_label(&mut self, label: &str) -> bool {
        let len_before = self.labels.len();
        self.labels.retain(|l| !l.eq_ignore_ascii_case(label));
        if self.labels.len() != len_before {
            self.touch();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_serde() {
        assert_eq!(serde_json::to_string(&Status::Open).unwrap(), r#""o""#);
        assert_eq!(serde_json::to_string(&Status::InProgress).unwrap(), r#""i""#);
        assert_eq!(serde_json::to_string(&Status::Closed).unwrap(), r#""c""#);
    }

    #[test]
    fn test_issue_type_serde() {
        assert_eq!(serde_json::to_string(&IssueType::Bug).unwrap(), r#""b""#);
        assert_eq!(serde_json::to_string(&IssueType::Feature).unwrap(), r#""f""#);
        assert_eq!(serde_json::to_string(&IssueType::Task).unwrap(), r#""t""#);
        assert_eq!(serde_json::to_string(&IssueType::Epic).unwrap(), r#""e""#);
    }

    #[test]
    fn test_issue_serde_short_keys() {
        let issue = Issue::new("pl-abc123".to_string(), "Test issue".to_string());
        let json = serde_json::to_string(&issue).unwrap();

        // Verify short keys are used
        assert!(json.contains(r#""pa":"#));
        assert!(json.contains(r#""s":"o""#));
        assert!(json.contains(r#""p":2"#));
        assert!(json.contains(r#""t":"t""#));
        assert!(json.contains(r#""ti":"Test issue""#));
    }
}

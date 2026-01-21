use crate::filter::line_contains;
use crate::issue::Issue;
use anyhow::{Context, Result};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// The default directory name for pearls storage
pub const PEARLS_DIR: &str = ".pearls";
/// The default issues file name
pub const ISSUES_FILE: &str = "issues.jsonl";
/// The Claude instructions file name
pub const CLAUDE_MD_FILE: &str = "CLAUDE.md";

/// Default CLAUDE.md content for AI assistants
pub const CLAUDE_MD_CONTENT: &str = r#"# Pearl Issue Tracking

This project uses `pearl` for issue tracking - a daemon-less, file-based issue tracker.

## Before starting work
```bash
pearl ready           # See what's ready to work on
pearl list -s open    # List all open issues
```

## When starting a task
```bash
pearl update <ID> -s in_progress
```

## When completing a task
```bash
pearl close <ID>
```

## Creating new issues for bugs/features discovered
```bash
pearl create "Title" -t bug -p 1      # Bug, high priority
pearl create "Title" -t feature -p 2  # Feature, medium priority
pearl create "Title" -t task          # Task (default)
```

## Checking project status
```bash
pearl stats
```

## Guidelines

- Check `pearl ready` at the start of a session to see available work
- Create issues for any bugs or improvements discovered during development
- Update issue status when starting/completing work
- Use appropriate priorities: P0=critical, P1=high, P2=medium, P3=low, P4=backlog
"#;

/// Find the pearls directory by walking up from the current directory
pub fn find_pearls_dir() -> Result<PathBuf> {
    let mut current = std::env::current_dir()?;

    loop {
        let pearls_dir = current.join(PEARLS_DIR);
        if pearls_dir.is_dir() {
            return Ok(pearls_dir);
        }

        if !current.pop() {
            anyhow::bail!(
                "Not a pearls repository (or any parent up to root).\n\
                 Run 'pearl init' to create one."
            );
        }
    }
}

/// Get the path to the issues file
pub fn issues_path() -> Result<PathBuf> {
    Ok(find_pearls_dir()?.join(ISSUES_FILE))
}

/// Initialize a new pearls repository in the current directory
/// If the repository already exists, updates templates but preserves issue data
/// Returns (path, is_new) tuple indicating if this was a fresh init
pub fn init_repository(path: &Path) -> Result<(PathBuf, bool)> {
    let pearls_dir = path.join(PEARLS_DIR);
    let is_new = !pearls_dir.exists();

    fs::create_dir_all(&pearls_dir)?;

    // Create empty issues file only if it doesn't exist (preserve existing data)
    let issues_file = pearls_dir.join(ISSUES_FILE);
    if !issues_file.exists() {
        File::create(&issues_file)?;
    }

    // Always update CLAUDE.md with latest instructions
    let claude_md_file = pearls_dir.join(CLAUDE_MD_FILE);
    fs::write(&claude_md_file, CLAUDE_MD_CONTENT)?;

    Ok((pearls_dir, is_new))
}

/// Load all issues from the JSONL file
pub fn load_all(path: &Path) -> Result<Vec<Issue>> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let file = File::open(path).context("Failed to open issues file")?;
    let reader = BufReader::new(file);

    let mut issues = Vec::new();
    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result.context("Failed to read line")?;
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let issue: Issue = serde_json::from_str(line)
            .with_context(|| format!("Failed to parse issue at line {}", line_num + 1))?;
        issues.push(issue);
    }

    Ok(issues)
}

/// Load issues matching a substring filter
pub fn load_filtered(path: &Path, needle: &str) -> Result<Vec<Issue>> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let file = File::open(path).context("Failed to open issues file")?;
    let reader = BufReader::new(file);

    let mut issues = Vec::new();
    for line_result in reader.lines() {
        let line = line_result.context("Failed to read line")?;
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        if line_contains(line, needle) {
            if let Ok(issue) = serde_json::from_str::<Issue>(line) {
                issues.push(issue);
            }
        }
    }

    Ok(issues)
}

/// Load issues matching multiple substring filters (AND logic)
pub fn load_filtered_multi(path: &Path, needles: &[&str]) -> Result<Vec<Issue>> {
    if needles.is_empty() {
        return load_all(path);
    }

    if !path.exists() {
        return Ok(Vec::new());
    }

    let file = File::open(path).context("Failed to open issues file")?;
    let reader = BufReader::new(file);

    let mut issues = Vec::new();
    for line_result in reader.lines() {
        let line = line_result.context("Failed to read line")?;
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        // Check all needles match
        if needles.iter().all(|n| line_contains(line, n)) {
            if let Ok(issue) = serde_json::from_str::<Issue>(line) {
                issues.push(issue);
            }
        }
    }

    Ok(issues)
}

/// Load a single issue by ID
pub fn load_one(path: &Path, id: &str) -> Result<Option<Issue>> {
    let needle = format!(r#""id":"{}""#, id);
    let mut issues = load_filtered(path, &needle)?;
    Ok(issues.pop())
}

/// Count lines matching a substring filter (no JSON parsing)
pub fn count_matching(path: &Path, needle: &str) -> Result<usize> {
    if !path.exists() {
        return Ok(0);
    }

    let file = File::open(path).context("Failed to open issues file")?;
    let reader = BufReader::new(file);

    let count = reader
        .lines()
        .map_while(Result::ok)
        .filter(|l| !l.trim().is_empty())
        .filter(|l| line_contains(l, needle))
        .count();

    Ok(count)
}

/// Count total issues (no JSON parsing)
pub fn count_all(path: &Path) -> Result<usize> {
    if !path.exists() {
        return Ok(0);
    }

    let file = File::open(path).context("Failed to open issues file")?;
    let reader = BufReader::new(file);

    let count = reader
        .lines()
        .map_while(Result::ok)
        .filter(|l| !l.trim().is_empty())
        .count();

    Ok(count)
}

/// Save all issues to the JSONL file
/// Issues are sorted by ID for stable git diffs
pub fn save_all(path: &Path, issues: &mut [Issue]) -> Result<()> {
    // Sort by ID for stable diffs
    issues.sort_by(|a, b| a.id.cmp(&b.id));

    let file = File::create(path).context("Failed to create issues file")?;
    let mut writer = BufWriter::new(file);

    for issue in issues {
        let json = serde_json::to_string(issue)?;
        writeln!(writer, "{}", json)?;
    }

    writer.flush()?;
    Ok(())
}

/// Add a single issue to the store
pub fn add_issue(path: &Path, issue: &Issue) -> Result<()> {
    let mut issues = load_all(path)?;
    issues.push(issue.clone());
    save_all(path, &mut issues)
}

/// Update an issue in the store
pub fn update_issue(path: &Path, updated: &Issue) -> Result<bool> {
    let mut issues = load_all(path)?;

    let mut found = false;
    for issue in &mut issues {
        if issue.id == updated.id {
            *issue = updated.clone();
            found = true;
            break;
        }
    }

    if found {
        save_all(path, &mut issues)?;
    }

    Ok(found)
}

/// Delete an issue from the store
pub fn delete_issue(path: &Path, id: &str) -> Result<bool> {
    let mut issues = load_all(path)?;
    let original_len = issues.len();
    issues.retain(|i| i.id != id);

    if issues.len() != original_len {
        save_all(path, &mut issues)?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Check if an issue ID exists
pub fn exists(path: &Path, id: &str) -> Result<bool> {
    let needle = format!(r#""id":"{}""#, id);
    Ok(count_matching(path, &needle)? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn create_test_issues() -> Vec<Issue> {
        vec![
            {
                let mut i = Issue::new("pl-aaaaaa".to_string(), "First issue".to_string());
                i.priority = 1;
                i
            },
            {
                let mut i = Issue::new("pl-bbbbbb".to_string(), "Second issue".to_string());
                i.priority = 2;
                i
            },
        ]
    }

    #[test]
    fn test_save_and_load() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("issues.jsonl");

        let mut issues = create_test_issues();
        save_all(&path, &mut issues).unwrap();

        let loaded = load_all(&path).unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].id, "pl-aaaaaa");
        assert_eq!(loaded[1].id, "pl-bbbbbb");
    }

    #[test]
    fn test_load_filtered() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("issues.jsonl");

        let mut issues = create_test_issues();
        save_all(&path, &mut issues).unwrap();

        // Filter by priority
        let p1_issues = load_filtered(&path, r#""p":1,"#).unwrap();
        assert_eq!(p1_issues.len(), 1);
        assert_eq!(p1_issues[0].title, "First issue");
    }

    #[test]
    fn test_load_one() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("issues.jsonl");

        let mut issues = create_test_issues();
        save_all(&path, &mut issues).unwrap();

        let issue = load_one(&path, "pl-aaaaaa").unwrap();
        assert!(issue.is_some());
        assert_eq!(issue.unwrap().title, "First issue");

        let none = load_one(&path, "pl-ffffff").unwrap();
        assert!(none.is_none());
    }

    #[test]
    fn test_count_matching() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("issues.jsonl");

        let mut issues = create_test_issues();
        save_all(&path, &mut issues).unwrap();

        assert_eq!(count_matching(&path, r#""s":"o""#).unwrap(), 2);
        assert_eq!(count_matching(&path, r#""p":1,"#).unwrap(), 1);
        assert_eq!(count_all(&path).unwrap(), 2);
    }
}

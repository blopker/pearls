use crate::filter::FilterPatterns;
use crate::output::{format_stats, format_stats_json, Stats};
use crate::ready::{compute_blocked, compute_ready};
use crate::store;
use anyhow::Result;

pub struct StatsOptions {
    pub json: bool,
}

impl Default for StatsOptions {
    fn default() -> Self {
        Self { json: false }
    }
}

/// Show statistics about issues
pub fn run(options: StatsOptions) -> Result<()> {
    let path = store::issues_path()?;

    let mut stats = Stats::new();

    // Count by status (no JSON parsing needed)
    stats.open = store::count_matching(&path, FilterPatterns::status_open())?;
    stats.in_progress = store::count_matching(&path, FilterPatterns::status_in_progress())?;
    stats.closed = store::count_matching(&path, FilterPatterns::status_closed())?;
    stats.total = stats.open + stats.in_progress + stats.closed;

    // Count by priority (no JSON parsing needed)
    for p in 0..5 {
        stats.by_priority[p] = store::count_matching(&path, &FilterPatterns::priority(p as u8))?;
    }

    // Count by type (no JSON parsing needed)
    stats.by_type[0] = store::count_matching(&path, FilterPatterns::issue_type(crate::issue::IssueType::Bug))?;
    stats.by_type[1] = store::count_matching(&path, FilterPatterns::issue_type(crate::issue::IssueType::Feature))?;
    stats.by_type[2] = store::count_matching(&path, FilterPatterns::issue_type(crate::issue::IssueType::Task))?;
    stats.by_type[3] = store::count_matching(&path, FilterPatterns::issue_type(crate::issue::IssueType::Epic))?;

    // Ready/blocked requires parsing (need to check blocked_by arrays)
    // But we can optimize by only loading open issues
    let open_issues = store::load_filtered(&path, FilterPatterns::status_open())?;
    let in_progress = store::load_filtered(&path, FilterPatterns::status_in_progress())?;

    // Combine for blocking analysis
    let mut all_active = open_issues.clone();
    all_active.extend(in_progress);

    let ready = compute_ready(&all_active);
    let blocked = compute_blocked(&all_active);

    stats.ready = ready.len();
    stats.blocked = blocked.len();

    if options.json {
        println!("{}", format_stats_json(&stats));
    } else {
        println!("{}", format_stats(&stats));
    }

    Ok(())
}

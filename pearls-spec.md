# Pearls: A Simplified Issue Tracker for AI Coding Agents

**Version:** 0.1.0 (Spec)  
**Language:** Rust  
**Philosophy:** Do less, but do it well.

---

## Executive Summary

Pearls is a daemon-less, SQLite-free reimplementation of the core functionality of [Beads](https://github.com/steveyegge/beads). It provides AI coding agents with persistent memory via a git-backed issue tracker, but with radically simpler architecture.

### Design Constraints

- **Target file size:** ≤10MB JSONL (roughly 5,000-10,000 issues)
- **Cold start time:** <100ms (parse + index)
- **No background processes:** Every CLI call is stateless
- **Single file storage:** One `.pearls/issues.jsonl` file
- **Git is the only sync mechanism:** No custom replication

### What We Keep from Beads

- ✅ JSONL storage format (git-friendly)
- ✅ Hash-based IDs (collision-resistant)
- ✅ Dependency tracking (blocks, related)
- ✅ Ready work detection (unblocked issues)
- ✅ JSON output for agents (`--json`)
- ✅ Parent-child relationships (via `parent` field)

### What We Drop

- ❌ SQLite cache (parse JSONL every time — but with substring pre-filtering)
- ❌ Background daemon (stateless CLI)
- ❌ Dirty tracking (rewrite file on mutation)
- ❌ Auto-sync (user runs `git add/commit/push`)
- ❌ Agent Mail (git-only coordination)
- ❌ MCP server (CLI only for v1)
- ❌ Compaction (manual deletion instead)
- ❌ Comments/events tables (keep it simple)
- ❌ Four dependency types (just `blocked_by` and `related`)

---

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                      CLI (pearl)                        │
│  - Stateless: no daemon, no sockets                     │
│  - Every command: filter → parse → compute → write      │
└─────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                  Two-Phase Loading                       │
│  Phase 1: substring filter (memchr, fast byte-level)    │
│  Phase 2: JSON parse only matching lines                │
└─────────────────────────────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                   .pearls/issues.jsonl                   │
│  - One JSON object per line                             │
│  - Fixed field order (filter-friendly)                  │
│  - Git-tracked (user commits manually)                  │
└─────────────────────────────────────────────────────────┘
```

### The Substring Filter Optimization

Most commands don't need all issues. By structuring our JSONL with **fixed field ordering** and **short keys**, we can filter lines with simple substring matching before JSON parsing:

| Command | Filter String | What Gets Parsed |
|---------|---------------|------------------|
| `pearl list --status open` | `"s":"o"` | Only open issues |
| `pearl show pl-abc` | `"id":"pl-abc"` | Single line |
| `pearl list --priority 0` | `"p":0,` | Only P0 issues |
| `pearl children pl-abc` | `"pa":"pl-abc"` | Direct children only |
| `pearl ready` | `"s":"o"` | Open issues, then filter |

For a 10k issue file where 1k are open, `pearl list --status open` parses **1k lines instead of 10k**.

No regex needed — all patterns are literal strings. We use `memchr::memmem` for SIMD-accelerated substring search, or just `str::contains()` which is plenty fast.

### Why No SQLite?

For a 10MB JSONL file (~10k issues):
- **Full parse:** ~30-50ms in Rust (serde_json)
- **Filter + selective parse:** ~5-15ms for filtered queries
- **Total cold start:** Well under 100ms

The complexity saved:
- No schema migrations
- No cache invalidation bugs  
- No sync logic between SQLite ↔ JSONL
- No WAL files, journal files, lock files
- ~2000 fewer lines of code

### Why No Daemon?

The Beads daemon exists for auto-sync and batching. With Pearls:
1. We write JSONL immediately on mutation (<100ms)
2. User batches their own git commits
3. No import step — we always read fresh JSONL

---

## Data Model

### Issue

```rust
pub struct Issue {
    // Core identity
    pub id: String,              // "pl-a3f2dd" (always a hash)
    pub parent: Option<String>,  // Parent issue ID (for hierarchy)
    
    // Filterable fields (appear first in JSON, short keys)
    pub status: Status,          // open, in_progress, closed
    pub priority: u8,            // 0-4 (0=critical, 4=backlog)
    pub issue_type: IssueType,   // bug, feature, task, epic
    pub assignee: Option<String>,
    
    // Content
    pub title: String,
    pub description: Option<String>,
    pub labels: Vec<String>,
    
    // Timestamps
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    
    // Dependencies (stored inline)
    pub blocked_by: Vec<String>, // IDs blocking this issue
    pub related: Vec<String>,    // Soft links (informational only)
}

pub enum Status { Open, InProgress, Closed }
pub enum IssueType { Bug, Feature, Task, Epic }
```

### Dependency Model

Only two types (Beads has four):

| Type | Meaning | Affects Ready Work? |
|------|---------|---------------------|
| `blocked_by` | Hard blocker — cannot start until blockers close | Yes |
| `related` | Soft link — informational only | No |

We drop `parent-child` as a dependency type — use the `parent` field instead.
We drop `discovered-from` — can add later if needed.

### ID Format

All IDs are simple 6-character hashes. No special syntax for children.

```
pl-{6-hex-chars}
Examples: pl-a3f2dd, pl-b8e1c9, pl-c4d5e6
```

Hierarchy is expressed via the `parent` field:
```
pl-a3f2dd  (epic, parent: null)
pl-b8e1c9  (task, parent: "pl-a3f2dd")  
pl-c4d5e6  (task, parent: "pl-a3f2dd")
pl-d7e8f9  (subtask, parent: "pl-c4d5e6")
```

**Generation:**
```rust
fn generate_id(title: &str, timestamp: &DateTime<Utc>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(title.as_bytes());
    hasher.update(timestamp.to_rfc3339().as_bytes());
    hasher.update(Uuid::new_v4().as_bytes()); // Randomness for uniqueness
    let hash = hasher.finalize();
    format!("pl-{}", hex::encode(&hash[..3])) // 6 hex chars
}
```

---

## File Format

### Filter-Friendly JSONL

**Key insight:** We use **short keys** and **fixed field order** so substring filtering can pre-filter:

```
{"id":"...","pa":...,"s":"...","p":N,"t":"...","a":...,"ti":"...","de":...,...}
  │         │        │         │      │        │        │         │
  │         │        │         │      │        │        │         └─ description
  │         │        │         │      │        │        └─ title  
  │         │        │         │      │        └─ assignee
  │         │        │         │      └─ type (b/f/t/e)
  │         │        │         └─ priority (0-4)
  │         │        └─ status (o/i/c)
  │         └─ parent
  └─ id
```

**Field Mapping:**

| Field | Key | Values |
|-------|-----|--------|
| id | `id` | `"pl-a3f2dd"` |
| parent | `pa` | `"pl-a3f2dd"` or `null` |
| status | `s` | `"o"` / `"i"` / `"c"` |
| priority | `p` | `0` / `1` / `2` / `3` / `4` |
| type | `t` | `"b"` / `"f"` / `"t"` / `"e"` |
| assignee | `a` | `"alice"` or `null` |
| title | `ti` | `"Fix auth bug"` |
| description | `de` | `"Long text..."` or `null` |
| labels | `la` | `["backend","auth"]` |
| created_at | `ca` | `"2025-01-19T10:00:00Z"` |
| updated_at | `ua` | `"2025-01-19T10:00:00Z"` |
| closed_at | `xa` | `"2025-01-19T11:00:00Z"` or `null` |
| blocked_by | `bb` | `["pl-a3f2dd"]` |
| related | `re` | `["pl-b8e1c9"]` |

**Example File:**
```jsonl
{"id":"pl-a3f2dd","pa":null,"s":"o","p":1,"t":"e","a":"alice","ti":"Auth System","de":"Implement auth","la":["backend"],"ca":"2025-01-19T10:00:00Z","ua":"2025-01-19T10:00:00Z","xa":null,"bb":[],"re":[]}
{"id":"pl-b8e1c9","pa":"pl-a3f2dd","s":"o","p":2,"t":"t","a":null,"ti":"Login UI","de":null,"la":[],"ca":"2025-01-19T10:05:00Z","ua":"2025-01-19T10:05:00Z","xa":null,"bb":["pl-a3f2dd"],"re":[]}
{"id":"pl-c4d5e6","pa":null,"s":"c","p":2,"t":"f","a":"bob","ti":"Add OAuth","de":"OAuth2","la":["frontend"],"ca":"2025-01-19T09:00:00Z","ua":"2025-01-19T11:00:00Z","xa":"2025-01-19T11:00:00Z","bb":[],"re":["pl-a3f2dd"]}
```

### Filter Patterns

The short keys and predictable ordering make substring filtering fast and reliable:

```rust
// All open issues
load_filtered(path, r#""s":"o""#)?;

// All P0 issues  
load_filtered(path, r#""p":0,"#)?;

// All bugs
load_filtered(path, r#""t":"b""#)?;

// Children of pl-a3f2dd
load_filtered(path, r#""pa":"pl-a3f2dd""#)?;

// Specific issue
load_filtered(path, r#""id":"pl-a3f2dd""#)?;

// Assigned to alice
load_filtered(path, r#""a":"alice""#)?;

// Count open issues (no parsing)
count_matching(path, r#""s":"o""#)?;
```

---

## Implementation

### File Operations

**Filtered Read (most commands):**
```rust
use memchr::memmem::Finder;

fn load_filtered(path: &Path, needle: &str) -> Result<Vec<Issue>> {
    let file = File::open(path)?;
    let finder = Finder::new(needle);
    
    BufReader::new(file)
        .lines()
        .filter_map(|l| l.ok())
        .filter(|l| finder.find(l.as_bytes()).is_some())
        .filter_map(|l| serde_json::from_str(&l).ok())
        .collect()
}

// Examples:
let open = load_filtered(path, r#""s":"o""#)?;
let p0 = load_filtered(path, r#""p":0,"#)?;
let children = load_filtered(path, r#""pa":"pl-a3f2dd""#)?;
```

**Or even simpler (slightly slower but fine for <10MB):**
```rust
fn load_filtered(path: &Path, needle: &str) -> Result<Vec<Issue>> {
    let file = File::open(path)?;
    BufReader::new(file)
        .lines()
        .filter_map(|l| l.ok())
        .filter(|l| l.contains(needle))
        .filter_map(|l| serde_json::from_str(&l).ok())
        .collect()
}
```

**Single Issue Read:**
```rust
fn load_one(path: &Path, id: &str) -> Result<Option<Issue>> {
    let needle = format!(r#""id":"{}""#, id);
    load_filtered(path, &needle).map(|mut v| v.pop())
}
```

**Full Read (when needed):**
```rust
fn load_all(path: &Path) -> Result<Vec<Issue>> {
    let file = File::open(path)?;
    BufReader::new(file)
        .lines()
        .filter_map(|l| l.ok())
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(&l))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}
```

**Count (for stats):**
```rust
fn count_matching(path: &Path, needle: &str) -> Result<usize> {
    let file = File::open(path)?;
    let finder = Finder::new(needle);
    
    Ok(BufReader::new(file)
        .lines()
        .filter_map(|l| l.ok())
        .filter(|l| finder.find(l.as_bytes()).is_some())
        .count())
}

// Usage:
let open_count = count_matching(path, r#""s":"o""#)?;
let closed_count = count_matching(path, r#""s":"c""#)?;
let p0_count = count_matching(path, r#""p":0,"#)?;
```

**Write (custom serialization for field order):**
```rust
fn save_issues(path: &Path, issues: &mut [Issue]) -> Result<()> {
    issues.sort_by(|a, b| a.id.cmp(&b.id)); // Stable diffs
    
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);
    
    for issue in issues {
        write!(w, r#"{{"id":"{}","pa":"#, issue.id)?;
        write_opt_str(&mut w, &issue.parent)?;
        write!(w, r#","s":"{}","p":{},"t":"{}","a":"#, 
            status_char(issue.status), issue.priority, type_char(issue.issue_type))?;
        write_opt_str(&mut w, &issue.assignee)?;
        write!(w, r#","ti":"{}""#, escape(&issue.title))?;
        // ... remaining fields ...
        writeln!(w, "}}")?;
    }
    Ok(())
}
```

### Ready Work Algorithm

```rust
fn compute_ready(issues: &[Issue]) -> Vec<&Issue> {
    // Set of non-closed issue IDs (these are "blocking")
    let active: HashSet<&str> = issues.iter()
        .filter(|i| i.status != Status::Closed)
        .map(|i| i.id.as_str())
        .collect();
    
    // Open issues where all blockers are closed
    issues.iter()
        .filter(|i| i.status == Status::Open)
        .filter(|i| i.blocked_by.iter().all(|b| !active.contains(b.as_str())))
        .collect()
}
```

**Optimized version using pre-filtering:**
```rust
fn compute_ready_optimized(path: &Path) -> Result<Vec<Issue>> {
    // Phase 1: Get all open issues
    let open = load_filtered(path, r#""s":"o""#)?;
    
    // Phase 2: Get IDs of all non-closed issues (open + in_progress)
    // We need to check both patterns
    let mut active: HashSet<String> = HashSet::new();
    for issue in load_filtered(path, r#""s":"o""#)? {
        active.insert(issue.id);
    }
    for issue in load_filtered(path, r#""s":"i""#)? {
        active.insert(issue.id);
    }
    
    // Phase 3: Filter to those with no active blockers
    Ok(open.into_iter()
        .filter(|i| i.blocked_by.iter().all(|b| !active.contains(b)))
        .collect())
}
```

---

## CLI Interface

```
pearl
├── init                 Initialize .pearls/ directory
├── create <TITLE>       Create an issue
├── show <ID>            Show issue details  
├── list                 List issues (with filters)
├── update <ID>          Update issue fields
├── close <ID>...        Close issue(s)
├── reopen <ID>          Reopen a closed issue
├── delete <ID>          Delete an issue
├── ready                Show issues ready to work on
├── blocked              Show blocked issues
├── children <ID>        Show children of an issue
├── dep add              Add a dependency
├── dep rm               Remove a dependency  
├── dep tree <ID>        Show dependency tree
├── label add            Add label to issue
├── label rm             Remove label from issue
├── stats                Show statistics
```

### Key Commands

#### `pearl create`

```bash
pearl create <TITLE> [OPTIONS]

Options:
  -d, --description <TEXT>   Description (markdown)
  -p, --priority <0-4>       Priority (default: 2)
  -t, --type <TYPE>          bug|feature|task|epic (default: task)
  -a, --assignee <NAME>      Assignee
  -l, --labels <L1,L2>       Comma-separated labels
  --parent <ID>              Parent issue ID
  --blocked-by <ID>          Blocker (repeatable)
  --json                     Output as JSON
```

```bash
$ pearl create "Fix auth bug" -p 1 -t bug -l backend
Created: pl-a3f2dd

$ pearl create "Write tests" --parent pl-a3f2dd
Created: pl-b8e1c9 (child of pl-a3f2dd)
```

#### `pearl list`

```bash
pearl list [OPTIONS]

Options:
  --status <STATUS>     open|in_progress|closed
  --priority <N>        Filter by priority
  --type <TYPE>         bug|feature|task|epic
  --assignee <NAME>     Filter by assignee
  --label <LABEL>       Filter by label
  --parent <ID>         Direct children of ID
  --roots               Only root issues (no parent)
  --json                Output as JSON
```

```bash
$ pearl list --status open --priority 1
pl-a3f2dd [P1] [bug] Fix auth bug
pl-c4d5e6 [P1] [feature] Add OAuth

$ pearl list --parent pl-a3f2dd
pl-b8e1c9 [P2] [task] Write tests
pl-d7e8f9 [P2] [task] Update docs
```

**Implementation:** `--status open` → filter lines containing `"s":"o"` → parse matches only

#### `pearl ready`

```bash
pearl ready [OPTIONS]

Options:
  --limit <N>        Max results (default: 10)
  --priority <N>     Filter by priority
  --assignee <NAME>  Filter by assignee
  --json             Output as JSON
```

```bash
$ pearl ready
pl-c4d5e6 [P1] [feature] Add OAuth
pl-d7e8f9 [P2] [task] Update docs
pl-e0f1a2 [P2] [bug] Fix typo
```

#### `pearl children`

```bash
pearl children <ID> [--recursive] [--json]
```

**Implementation:** Filter lines containing `"pa":"<ID>"` — extremely fast.

#### `pearl dep add`

```bash
pearl dep add <ID> --blocked-by <BLOCKER_ID>
pearl dep add <ID> --related <OTHER_ID>
```

```bash
$ pearl dep add pl-b8e1c9 --blocked-by pl-a3f2dd
Added: pl-b8e1c9 is blocked by pl-a3f2dd
```

#### `pearl stats`

```bash
$ pearl stats
Issues: 42
  Open:        15
  In Progress: 5
  Closed:      22

By Priority:
  P0: 2  P1: 8  P2: 20  P3: 10  P4: 2

By Type:
  bug: 12  feature: 15  task: 10  epic: 5

Ready to work: 7
```

**Implementation:** Uses `count_matching()` — counts lines without JSON parsing.

---

## Crate Structure

```
pearls/
├── Cargo.toml
├── src/
│   ├── main.rs          # CLI (clap)
│   ├── lib.rs           
│   ├── store.rs         # JSONL read/write
│   ├── issue.rs         # Issue struct, serialization
│   ├── id.rs            # ID generation
│   ├── filter.rs        # Substring filtering with memchr
│   ├── ready.rs         # Ready work computation
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── create.rs
│   │   ├── list.rs
│   │   ├── show.rs
│   │   ├── update.rs
│   │   ├── close.rs
│   │   ├── ready.rs
│   │   ├── dep.rs
│   │   └── stats.rs
│   └── output.rs        # Human/JSON formatting
└── tests/
    └── integration.rs
```

### Dependencies

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
sha2 = "0.10"
hex = "0.4"
uuid = { version = "1", features = ["v4"] }
anyhow = "1"
thiserror = "1"
colored = "2"
memchr = "2"  # SIMD-accelerated substring search
```

Notably absent: no `regex`, no `grep-*` crates. All our filtering is literal substring matching.

### Performance Budget

| Operation | Target | Method |
|-----------|--------|--------|
| `pearl show <id>` | <20ms | Filter single line + parse |
| `pearl list --status open` | <50ms | Filter + parse matches |
| `pearl ready` | <100ms | Two filter passes + compute |
| `pearl create` | <100ms | Parse all + append + write |
| `pearl stats` | <30ms | Count lines, no parsing |

---

## Out of Scope (v1)

1. **Daemon** — Stateless CLI only
2. **SQLite cache** — JSONL is the only storage
3. **Auto-sync** — User manages git
4. **MCP server** — CLI only
5. **Compaction** — Delete old issues manually
6. **Comments** — Use description field
7. **Audit log** — Git history is the audit log
8. **Templates** — Copy-paste or scripts
9. **Web UI** — CLI only
10. **Multi-repo** — One `.pearls/` per repo

---

## Future (v2+)

If needed later:

1. **SQLite cache**: `pearl --cache` flag for huge repos
2. **MCP server**: For Claude Desktop
3. **Watch mode**: `pearl watch` for live reload
4. **GitHub import**: `pearl import --github`

But start simple.

---

## Summary

| Aspect | Beads | Pearls |
|--------|-------|--------|
| Storage | SQLite + JSONL + daemon sync | JSONL only |
| Query | SQLite indexes | Substring filter (memchr) |
| Cold start | ~10ms | ~20-80ms |
| Code size | ~15k LOC | ~1.5k LOC (est) |
| Dependencies | 4 types | 2 types |
| Hierarchy | Special ID syntax | `parent` field |
| Background | Daemon required | None |

**The bet:** For repos with <10k issues, substring filtering + selective parsing is fast enough, and the simplicity is worth it.

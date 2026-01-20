# Pearls

A simple, daemon-less issue tracker CLI for AI coding agents and humans alike.

## Philosophy

Pearls is a radically simple issue tracker that stores everything in a single JSONL file. No database, no daemon, no sync complexity—just a file you can commit to git.

- **Single file storage**: `.pearls/issues.jsonl`
- **Git is your sync**: No custom replication needed
- **Fast enough**: Substring filtering + selective JSON parsing handles 10k+ issues
- **AI-friendly**: `--json` output on every command

## Installation

```bash
cargo install --path .
```

Or build from source:

```bash
cargo build --release
./target/release/pearl --help
```

## Shell Completions

Generate completions for your shell:

```bash
# Bash - add to ~/.bashrc
eval "$(pearl completions bash)"

# Zsh - add to ~/.zshrc
eval "$(pearl completions zsh)"

# Fish - save to completions directory
pearl completions fish > ~/.config/fish/completions/pearl.fish
```

## Quick Start

```bash
# Initialize a pearls repository
pearl init

# Create some issues
pearl create "Build authentication system" -p 1 -t epic -l backend
pearl create "Implement login form" -p 2 -t task --parent pl-abc123
pearl create "Fix password validation bug" -p 1 -t bug -l security

# See what's ready to work on
pearl ready

# List all open issues
pearl list --status open

# Show statistics
pearl stats
```

## Commands

### Repository Management

```bash
pearl init                    # Initialize .pearls/ directory
```

### Creating Issues

```bash
pearl create <TITLE> [OPTIONS]

Options:
  -d, --description <TEXT>    Description (markdown)
  -p, --priority <0-4>        Priority (default: 2)
                              0=critical, 1=high, 2=medium, 3=low, 4=backlog
  -t, --type <TYPE>           bug|feature|task|epic (default: task)
  -a, --assignee <NAME>       Assignee
  -l, --labels <L1,L2>        Comma-separated labels
  --parent <ID>               Parent issue ID
  --blocked-by <ID>           Blocker (repeatable)
  --json                      Output as JSON
```

### Viewing Issues

```bash
pearl show <ID> [--json]      # Show issue details
pearl list [OPTIONS]          # List issues with filters

List Options:
  -s, --status <STATUS>       open|in_progress|closed
  -p, --priority <N>          Filter by priority (0-4)
  -t, --type <TYPE>           bug|feature|task|epic
  -a, --assignee <NAME>       Filter by assignee
  -l, --label <LABEL>         Filter by label
  --parent <ID>               Show children of this issue
  --roots                     Only root issues (no parent)
  --json                      Output as JSON
```

### Updating Issues

```bash
pearl update <ID> [OPTIONS]

Options:
  --title <TEXT>              New title
  -d, --description <TEXT>    New description
  -s, --status <STATUS>       open|in_progress|closed
  -p, --priority <N>          Priority (0-4)
  -t, --type <TYPE>           bug|feature|task|epic
  -a, --assignee <NAME>       Assignee
  --clear-assignee            Remove assignee
  --parent <ID>               Set parent issue
  --clear-parent              Remove parent
  --json                      Output as JSON
```

### Issue Lifecycle

```bash
pearl close <ID>...           # Close one or more issues
pearl reopen <ID>             # Reopen a closed issue
pearl delete <ID> [--force]   # Delete an issue
```

### Work Management

```bash
pearl ready [OPTIONS]         # Show issues ready to work on
                              # (open, not blocked)
Options:
  -l, --limit <N>             Max results (default: 10)
  -p, --priority <N>          Filter by priority
  -a, --assignee <NAME>       Filter by assignee
  --json                      Output as JSON

pearl blocked [--json]        # Show blocked issues
```

### Hierarchy

```bash
pearl children <ID>           # Show direct children
pearl children <ID> -r        # Show recursive tree
```

### Dependencies

```bash
pearl dep add <ID> --blocked-by <BLOCKER_ID>   # Add blocker
pearl dep add <ID> --related <OTHER_ID>        # Add soft link
pearl dep rm <ID> --blocked-by <BLOCKER_ID>    # Remove blocker
pearl dep rm <ID> --related <OTHER_ID>         # Remove soft link
pearl dep tree <ID>                            # Show dependency tree
```

### Labels

```bash
pearl label add <ID> <LABEL>...    # Add labels
pearl label rm <ID> <LABEL>...     # Remove labels
```

### Statistics

```bash
pearl stats [--json]          # Show issue statistics
```

## ID Format

All issue IDs follow the format `pl-{6-hex-chars}`:

```
pl-a3f2dd
pl-b8e1c9
pl-c4d5e6
```

## Priority Levels

| Priority | Meaning |
|----------|---------|
| P0 | Critical - drop everything |
| P1 | High - do soon |
| P2 | Medium - normal priority (default) |
| P3 | Low - when you have time |
| P4 | Backlog - someday maybe |

## Issue Types

| Type | Use for |
|------|---------|
| `bug` | Something broken |
| `feature` | New functionality |
| `task` | General work item (default) |
| `epic` | Large initiative with children |

## Dependency Model

Pearls supports two types of dependencies:

| Type | Meaning | Affects Ready? |
|------|---------|----------------|
| `blocked_by` | Hard blocker—cannot start until blocker closes | Yes |
| `related` | Soft link—informational only | No |

An issue is **ready** when:
1. Status is `open` (not `in_progress` or `closed`)
2. All issues in `blocked_by` are `closed`

## File Format

Issues are stored in `.pearls/issues.jsonl` as newline-delimited JSON with short keys for efficient filtering:

```jsonl
{"id":"pl-a3f2dd","pa":null,"s":"o","p":1,"t":"e","a":"alice","ti":"Auth System","de":"Implement auth","la":["backend"],"ca":"2025-01-19T10:00:00Z","ua":"2025-01-19T10:00:00Z","xa":null,"bb":[],"re":[]}
```

Field mapping:

| Field | Key | Values |
|-------|-----|--------|
| id | `id` | `"pl-a3f2dd"` |
| parent | `pa` | `"pl-a3f2dd"` or `null` |
| status | `s` | `"o"` / `"i"` / `"c"` |
| priority | `p` | `0-4` |
| type | `t` | `"b"` / `"f"` / `"t"` / `"e"` |
| assignee | `a` | `"name"` or `null` |
| title | `ti` | `"text"` |
| description | `de` | `"text"` or `null` |
| labels | `la` | `["label1", "label2"]` |
| created_at | `ca` | ISO 8601 timestamp |
| updated_at | `ua` | ISO 8601 timestamp |
| closed_at | `xa` | ISO 8601 timestamp or `null` |
| blocked_by | `bb` | `["pl-id1", "pl-id2"]` |
| related | `re` | `["pl-id1", "pl-id2"]` |

## Git Workflow

Pearls is designed for git-based collaboration:

```bash
# Make changes
pearl create "New feature" -t feature
pearl close pl-abc123

# Commit your changes
git add .pearls/issues.jsonl
git commit -m "Close auth feature, add new feature"
git push
```

## JSON Output

Every command supports `--json` for machine-readable output:

```bash
pearl list --status open --json
pearl stats --json
pearl show pl-abc123 --json
```

## License

MIT

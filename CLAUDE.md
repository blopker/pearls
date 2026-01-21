# Pearls Project

A daemon-less, SQLite-free issue tracker CLI.

## Build Commands

```bash
command make build    # Build debug version
command make test     # Run tests
command make check    # Run clippy
```

## Issue Tracking

This project uses `pearl` (itself!) for issue tracking. The binary is `pearl`. If you make changes to this repo and want to test the changes, you'll need to run `make install` first.

### Before starting work
```bash
pearl ready           # See what's ready to work on
pearl list -s open    # List all open issues
```

### When starting a task
```bash
pearl update <ID> -s in_progress
```

### When completing a task
```bash
pearl close <ID>
```

### Creating new issues for bugs/features discovered
```bash
pearl create "Title" -t bug -p 1      # Bug, high priority
pearl create "Title" -t feature -p 2  # Feature, medium priority
pearl create "Title" -t task          # Task (default)
```

### Checking project status
```bash
pearl stats
```

## Guidelines

- Check `pearl ready` at the start of a session to see available work
- Create issues for any bugs or improvements discovered during development
- Update issue status when starting/completing work
- Use appropriate priorities: P0=critical, P1=high, P2=medium, P3=low, P4=backlog


# Testing

Use the folder `tmp_test` in this repo when doing final testing on the CLI. This folder is git ignored.

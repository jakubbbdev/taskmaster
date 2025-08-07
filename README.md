# TaskMaster

A powerful terminal-based task management system written in Rust.

## Installation

```bash
cargo build --release
```

## Usage

### Add a new task

```bash
cargo run -- add "Task title" --description "Task description" --priority high --tags "tag1,tag2" --deadline "2024-12-31"
```

### List tasks

```bash
# List all tasks
cargo run -- list

# List with filter
cargo run -- list --filter pending

# List with sort
cargo run -- list --sort priority

# Available filters: all, pending, completed, overdue
# Available sorts: created-at, updated-at, priority, deadline, title, completion
```

### Complete a task

```bash
cargo run -- complete <task-id>
```

### Delete a task

```bash
cargo run -- delete <task-id>
```

### Show statistics

```bash
cargo run -- stats
```

### Interactive mode

```bash
cargo run -- interactive
```

## Priority Levels

- low (l)
- medium (med, m)
- high (h)
- critical (crit, c)

## Date Formats

Supported deadline formats:
- YYYY-MM-DD
- YYYY-MM-DD HH:MM
- DD.MM.YYYY
- DD.MM.YYYY HH:MM

## Data Storage

Tasks are stored in JSON format at:
- Windows: `%APPDATA%/taskmaster/tasks.json`
- Linux/macOS: `~/.config/taskmaster/tasks.json` 
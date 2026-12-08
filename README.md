# goal

> **v1** — Finite goals, measured by output.

`goal` is a minimalist CLI for tracking finite, deadline-bound goals in your terminal. Instead of endless to-do lists, it focuses on measurable outcomes, daily actions, and pace.

## Installation

Build and install from source using Cargo:

```bash
cargo install --path .
```

Or build the release binary:

```bash
cargo build --release
```

## Usage

Run `goal` (or `goal status`) to view active goals. Leave out any argument on any command and you'll be prompted for it interactively.

```bash
goal                          # Show active goals (default)
goal new                      # Create a new goal, step by step
goal do <action> [note]       # Log output for an action (-n/--count, -y/--yesterday)
goal got <id> <total> [ev]    # Set the outcome total, with evidence (-y/--yesterday)
goal check <id> <num> [ev]    # Tick a checkpoint (-y/--yesterday)
goal cal [action]             # Month view of actions (-m/--month YYYY-MM)
goal move <id> <date> [why]   # Move a deadline (once per goal)
goal kill <id> [reason]       # Abandon a goal, with a reason
goal retro <id> [text]        # Close an ended goal with a retrospective
goal history [id]             # View everything you've logged
goal grave                    # View closed goals
```

## Storage

All events are stored in an append-only JSONL log at `~/.goal.jsonl` by default. You can override this location by setting the `GOAL_FILE` environment variable:

```bash
export GOAL_FILE=/path/to/my-goals.jsonl
```

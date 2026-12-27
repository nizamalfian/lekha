# lekha

**lekha** refers to a Sanskrit/Indic-derived word which means "writing," "script," or "letter".

This is a simple to-do app for the terminal, built with Rust.

## Requirements

- Rust (edition 2024, so Rust 1.85 or newer)

## Setup

```bash
git clone <repo-url>
cd lekha
cargo build --release
```

Run it from the project root. Tasks are stored in `resources/tasks.json`.

## Usage

```bash
cargo run -- <command>
```

| Command        | Description         |
| -------------- | ------------------- |
| `add "<text>"` | Add a new task      |
| `list`         | Show all tasks      |
| `done <id>`    | Mark a task as done |
| `remove <id>`  | Delete a task       |

`<id>` is the task number shown by `list` (starts at 1).

## Example

```bash
$ cargo run -- add "Belajar Rust"
New task has been added!

$ cargo run -- add "Belajar Kotlin"
New task has been added!

$ cargo run -- list
Printing task list...
1. | | Belajar Rust
2. | | Belajar Kotlin

$ cargo run -- done 1
Task 1 is done

$ cargo run -- list
Printing task list...
1. |x| Belajar Rust
2. | | Belajar Kotlin

$ cargo run -- remove 2
Task 2 is removed
```

Use the compiled binary directly (no `cargo run --`):

```bash
./target/release/lekha list
```

## Data format

`resources/tasks.json`:

```json
{
  "tasks": [{ "description": "Placeholder task", "done": false }]
}
```

## Notes

- An invalid `<id>` returns `Error: task number N is not found!`.
- Running from another directory won't find `resources/tasks.json`.

# Todo CLI

A simple command-line todo tracker written in Rust.

## Description

Todo CLI is a lightweight command-line application for managing your todo list. It allows you to add tasks, list them, mark them as done, and remove them. All data is stored in a local `todo.txt` file in JSON Lines format.

## Features

- Add new todo items with descriptions
- List all current todos
- Mark todos as completed
- Remove todos from the list
- Persistent storage using a local file

## Usage

Run the application using `cargo run` followed by the command, or use the built binary directly.

### Commands

- `add <description>`: Add a new todo item
- `list`: Display all current todos
- `done <id>`: Mark a todo as completed by its ID
- `remove <id>`: Remove a todo by its ID

### Examples

Add a new todo:
```bash
cargo run -- add "Buy groceries"
```

List all todos:
```bash
cargo run -- list
```

Mark a todo as done (assuming ID 0):
```bash
cargo run -- done 0
```

Remove a todo (assuming ID 1):
```bash
cargo run -- remove 1
```

## Data Storage

Todos are stored in a file named `todo.txt` in the current working directory. Each todo is stored as a JSON object on a separate line:

```json
{"id":0,"description":"Buy groceries","status":"ongoing"}
{"id":1,"description":"Finish project","status":"done"}
```
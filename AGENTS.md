# Repository Guidelines

## About

Kanri is a workspace manager CLI. It has functionality to manage projects and create them using Lua blueprints. This is a Rust 2024 project.

## Structure

- `src/blueprints` - Blueprints engine, storage and modules.
- `src/commands` - Handlers for CLI commands.
- `src/tests` - Integration tests.
- `src/autocomplete.rs` - Logic for autocomplete feature.
- `src/backup.rs` - Logic to load and save backups.
- `src/cli.rs` - CLI parsing.
- `src/config.rs` - Configuration structure and save/load logic.
- `src/lib.rs` - Just a lot of `mod`.
- `src/library.rs` - Library management (loading projects list, creating new projects, etc).
- `src/main.rs` - Kanri's entry point.
- `src/migrations.rs` - Migrations for configuration.
- `src/platform.rs` - Platform-related code (get default editor/shell, directories, etc).
- `src/program.rs` - Programs launching.
- `src/terminal.rs` - Terminal I/O.

## Commit & Pull Request Guidelines

Use the history's Conventional Commit style: `feat:`, `fix:`, `refactor:`, `docs:`, or `chore:`, optionally scoped, such as `feat(config): ...`. Keep subjects concise and imperative. PRs should explain the problem, resulting behavior, and validation performed; link relevant issues. Update `docs/` when CLI behavior or configuration changes, and note platform-specific effects.

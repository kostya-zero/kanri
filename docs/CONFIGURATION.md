# Configuration Manual

Kanri uses a TOML configuration file to define workspaces and select the active editor and shell profile.

## Configuration file

On startup, Kanri creates a default configuration file if it does not exist. The file is stored in Kanri's platform configuration directory as `config.toml`.

Common locations are:

- **Windows**: the platform config directory for Kanri, usually under `%APPDATA%` or another directory selected by the OS/environment.
- **macOS**: `$HOME/Library/Application Support/kanri/config.toml` or the configured XDG location.
- **Linux**: `$XDG_CONFIG_HOME/kanri/config.toml` or `$HOME/.config/kanri/config.toml`.

To print the exact path on your machine, run:

```shell
kanri config path
```

Kanri generates defaults from your environment where possible, including `VISUAL`, `EDITOR`, `SHELL`, and on Windows `COMSPEC`.

> [!NOTE]
> On Windows, Kanri appends `.cmd` to Code-family editor names when needed. This applies to editors such as Visual Studio Code, VS Codium, Cursor, and Windsurf.

## Configuration structure

The generated values depend on your platform and environment. This example shows the schema; replace the editor and shell values with programs available on your machine.

```toml
version = "3"

[workspaces]
projects = "/home/user/Projects"
work = "/home/user/Work"

[options]
current_profile = "default"
display_hidden = false

[profiles.default]
editor = "code"
editor_args = ["."]
editor_fork_mode = true
shell = "bash"
```

Configuration uses strict keys. Unknown fields are rejected.

## Manage configuration from the CLI

```shell
# Open config.toml in the current profile's editor.
kanri config edit

# Print the config path.
kanri config path

# Reset configuration to defaults.
kanri config reset --yes
```

After saving the defaults, Kanri prints `Configuration reset`.

## Parameters

### `version`

Configuration schema version. Kanri uses this to run automatic migrations when possible.

### Workspaces

Each key names a workspace, and its value is the path to an existing directory containing projects. Pass the workspace name before the project name, as in `kanri open projects bookshelf`. Use `kanri list` to see projects grouped by workspace, or `kanri list --plain` to print one `workspace/project` per line.

`kanri clone` shows Git's own output. `kanri remove projects bookshelf --yes` prints `Removed projects/bookshelf` after deletion succeeds.

When generating defaults, Kanri looks for existing directories named `Projects`, `Code`, `Dev`, `Development`, `Workspace`, `Workspaces`, `Work`, `Repos`, `Repositories`, `Source`, `Sources`, `Git`, or `GitHub` directly under your home directory. Each match becomes a workspace with a lowercase name. If none exists, the default config points the `projects` workspace at `$HOME/Projects`.

When migrating a version 2 config, Kanri keeps the configured project directory as a workspace named after the directory. It uses `projects` if the path has no final component.

### `[options]`

- `current_profile` - Name of the active profile in `[profiles]`.
- `display_hidden` - Whether directories whose names start with `.` are listed as projects. Defaults to `false`.

### `[profiles]`

Profiles configure editor and shell behavior. See [Profiles](PROFILES.md).

## Related files

Kanri also stores blueprints in the configuration directory:

```text
<config directory>/blueprints/*.lua
```

See [Blueprints and Lua API](BLUEPRINTS.md).

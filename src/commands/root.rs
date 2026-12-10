use anyhow::{Result, anyhow, bail, ensure};
use colored::Colorize;

use crate::{
    blueprints::{engine::BlueprintEngine, storage::Blueprints},
    cli::{CloneArgs, ListArgs, NewArgs, OpenArgs, RemoveArgs, RenameArgs},
    config::Config,
    platform::{self},
    print_error,
    program::{LaunchOptions, launch_program},
    terminal::is_terminal,
    workspace::{CloneOptions, Workspace, WorkspaceError},
};

fn load_workspace(config: &Config, name: &str) -> Result<Workspace> {
    let path = config
        .workspaces
        .get(name)
        .ok_or_else(|| anyhow!("Workspace '{name}' not found."))?;
    Ok(Workspace::new(path, config.options.display_hidden)?)
}

pub fn handle_new(args: NewArgs) -> Result<()> {
    let config = Config::load(platform::config_file())?;
    let mut workspace = load_workspace(&config, &args.workspace)?;

    let blueprint_obj: Option<(String, String)> = if let Some(blueprint_name) = args.blueprint {
        let blueprint_code = Blueprints::read(&blueprint_name)?;
        Some((blueprint_name, blueprint_code))
    } else {
        None
    };
    workspace.create(&args.name)?;

    if let Some(blueprint) = blueprint_obj {
        let project_dir = workspace
            .get(&args.name)
            .ok_or(WorkspaceError::ProjectNotFound)?;
        let file_name = Blueprints::path(&blueprint.0)?
            .file_name()
            .expect("blueprint path always ends with a file name")
            .to_string_lossy()
            .to_string();
        let engine = BlueprintEngine::init(project_dir, file_name, args.name.clone(), false)
            .map_err(|e| anyhow!(e.to_string()))?;
        println!(
            "Running blueprint engine for '{}' blueprint...",
            blueprint.0
        );
        if let mlua::Result::Err(e) = engine.run(&blueprint.1) {
            print_error!("An error occurred in Lua engine: {}", e);
            workspace.delete(&args.name)?;
            bail!("Failed to generate project from blueprint. See Lua error above.")
        }

        println!(
            "Created {}/{} from blueprint '{}'",
            args.workspace, args.name, blueprint.0
        );
        return Ok(());
    }

    println!("Created {}/{}", args.workspace, args.name);

    Ok(())
}

pub fn handle_clone(args: CloneArgs) -> Result<()> {
    let config = Config::load(platform::config_file())?;

    let clone_options = CloneOptions {
        remote: args.remote,
        name: args.name,
        branch: args.branch,
    };

    let projects = load_workspace(&config, &args.workspace)?;

    projects.clone(&clone_options)?;

    Ok(())
}

pub fn handle_open(args: OpenArgs) -> Result<()> {
    let config_path = platform::config_file();
    let config = Config::load(&config_path)?;
    let workspace = load_workspace(&config, &args.workspace)?;
    let path = workspace
        .get(&args.name)
        .ok_or(WorkspaceError::ProjectNotFound)?;

    if args.path {
        println!("{}", path.to_string_lossy());
        return Ok(());
    }

    if !is_terminal() {
        return Err(anyhow!(
            "Opening projects in non-interactive mode is not supported."
        ));
    }

    let profile = config.get_profile(&config.options.current_profile)?;

    let (program, launch_args, fork_mode) = if args.shell {
        (&profile.shell, Vec::<String>::new(), false)
    } else {
        (
            &profile.editor,
            profile.editor_args.clone(),
            profile.editor_fork_mode,
        )
    };

    ensure!(
        !program.is_empty(),
        "Required program is not specified in configuration file."
    );

    let launch_options = LaunchOptions {
        program,
        args: launch_args,
        cwd: Some(path),
        fork_mode,
        quiet: false,
        env: args
            .shell
            .then(|| vec![("KANRI_SESSION".to_string(), "1".to_string())]),
    };

    launch_program(launch_options)?;
    Ok(())
}

pub fn handle_list(args: ListArgs) -> Result<()> {
    let config = Config::load(platform::config_file())?;

    for (name, ws) in config.workspaces {
        if !args.plain {
            println!("{}", name.bold());
        }
        let workspace = Workspace::new(&ws, config.options.display_hidden)?;
        for project_name in workspace.get_names() {
            if args.plain {
                println!("{name}/{project_name}");
            } else {
                println!(" {project_name}");
            }
        }
    }

    Ok(())
}

pub fn handle_rename(args: RenameArgs) -> Result<()> {
    let config = Config::load(platform::config_file())?;
    let mut projects = load_workspace(&config, &args.workspace)?;

    projects.rename(&args.old_name, &args.new_name)?;
    println!(
        "Renamed {}/{} to {}/{}",
        args.workspace, args.old_name, args.workspace, args.new_name
    );
    Ok(())
}

pub fn handle_remove(args: RemoveArgs) -> Result<()> {
    let config = Config::load(platform::config_file())?;
    let mut projects = load_workspace(&config, &args.workspace)?;

    if !args.yes {
        bail!("Pass `--yes` flag to confirm.");
    }

    projects.delete(&args.name)?;
    println!("Removed {}/{}", args.workspace, args.name);
    Ok(())
}

const KANRI_ZEN: [&str; 10] = [
    "Projects should be simple.",
    "Each command does one thing well.",
    "Configuration is explicit.",
    "Sensible defaults guide the way.",
    "The shell is a friend.",
    "Blueprints accelerate your workflow.",
    "Cross-platform by design.",
    "Clear messages beat surprises.",
    "Your editor is respected.",
    "Enjoy your work.",
];

pub fn handle_zen() -> Result<()> {
    println!("{}", "========  THE ZEN OF KANRI  ========".bold().white());
    for line in KANRI_ZEN.iter() {
        println!(" {} {line}", "*".dimmed());
    }
    Ok(())
}

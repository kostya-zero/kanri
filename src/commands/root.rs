use anyhow::{Context, Result, anyhow, bail, ensure};
use colored::Colorize;

use crate::{
    blueprints::{engine::BlueprintEngine, storage::Blueprints},
    cli::{CloneArgs, ListArgs, NewArgs, OpenArgs, RemoveArgs, RenameArgs},
    config::Config,
    platform,
    program::{LaunchOptions, launch_program},
    terminal::is_terminal,
    workspace::{CloneOptions, Workspace},
};

fn load_workspace(config: &Config, name: &str) -> Result<Workspace> {
    let path = config
        .workspaces
        .get(name)
        .with_context(|| format!("workspace '{name}' not found"))?;
    Workspace::new(path, config.options.display_hidden)
        .with_context(|| format!("could not load workspace '{name}'"))
}

pub fn handle_new(args: NewArgs) -> Result<()> {
    let config = Config::load(platform::config_file())?;
    let mut workspace = load_workspace(&config, &args.workspace)?;

    let project = format!("{}/{}", args.workspace, args.name);
    let blueprint = if let Some(name) = args.blueprint {
        let code = Blueprints::read(&name).with_context(|| {
            format!("could not load blueprint '{name}' for project '{project}'")
        })?;
        let file_name = Blueprints::path(&name)?
            .file_name()
            .expect("blueprint path always ends with a file name")
            .to_string_lossy()
            .into_owned();
        Some((name, file_name, code))
    } else {
        None
    };
    workspace
        .create(&args.name)
        .with_context(|| format!("could not create project '{project}'"))?;

    if let Some((name, file_name, code)) = blueprint {
        let project_dir = workspace
            .get(&args.name)
            .expect("creating a project adds it to the workspace");
        let result = BlueprintEngine::init(project_dir, file_name, args.name.clone(), false)
            .and_then(|engine| {
                println!("Running blueprint engine for '{name}' blueprint...");
                engine.run(&code)
            });
        if let Err(lua_error) = result {
            let mut diagnostic = lua_error.to_string();
            if let Err(cleanup_error) = workspace.delete(&args.name) {
                diagnostic.push_str(&format!(
                    "\ncould not remove incomplete project '{project}': {cleanup_error}"
                ));
            }
            return Err(anyhow!(diagnostic)).with_context(|| {
                format!("could not create project '{project}' from blueprint '{name}'")
            });
        }

        println!("Created {project} from blueprint '{name}'");
        return Ok(());
    }

    println!("Created {project}");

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

    projects.clone(&clone_options).with_context(|| {
        format!(
            "could not clone repository into workspace '{}'",
            args.workspace
        )
    })?;

    Ok(())
}

pub fn handle_open(args: OpenArgs) -> Result<()> {
    let config_path = platform::config_file();
    let config = Config::load(&config_path)?;
    let workspace = load_workspace(&config, &args.workspace)?;
    let path = workspace
        .get(&args.name)
        .with_context(|| format!("project '{}/{}' not found", args.workspace, args.name))?;

    if args.path {
        println!("{}", path.to_string_lossy());
        return Ok(());
    }

    if !is_terminal() {
        bail!(
            "cannot open project '{}/{}' in non-interactive mode",
            args.workspace,
            args.name
        );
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
        "{} is not configured for profile '{}'",
        if args.shell { "shell" } else { "editor" },
        config.options.current_profile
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

    launch_program(launch_options)
        .with_context(|| format!("could not open project '{}/{}'", args.workspace, args.name))?;
    Ok(())
}

pub fn handle_list(args: ListArgs) -> Result<()> {
    let config = Config::load(platform::config_file())?;

    for (name, ws) in config.workspaces {
        let workspace = Workspace::new(&ws, config.options.display_hidden)
            .with_context(|| format!("could not load workspace '{name}'"))?;
        if !args.plain {
            println!("{}", name.bold());
        }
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

    projects
        .rename(&args.old_name, &args.new_name)
        .with_context(|| {
            format!(
                "could not rename project '{}/{}' to '{}'",
                args.workspace, args.old_name, args.new_name
            )
        })?;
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
        bail!(
            "pass `--yes` to remove project '{}/{}'",
            args.workspace,
            args.name
        );
    }

    projects.delete(&args.name).with_context(|| {
        format!(
            "could not remove project '{}/{}'",
            args.workspace, args.name
        )
    })?;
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

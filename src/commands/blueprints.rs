use anyhow::{Context, Result, anyhow, bail, ensure};
use std::{fs, path::Path};

use crate::{
    blueprints::{engine::BlueprintEngine, storage::Blueprints},
    cli::BlueprintsCommands,
    config::Config,
    platform, print_title,
    program::{LaunchOptions, launch_program},
};

pub fn handle(command: BlueprintsCommands) -> Result<()> {
    match command {
        BlueprintsCommands::New { name } => handle_new(&name),
        BlueprintsCommands::Edit { name } => handle_edit(&name),
        BlueprintsCommands::List => handle_list(),
        BlueprintsCommands::Check { name } => handle_check(&name),
        BlueprintsCommands::Remove { name } => handle_remove(&name),
    }
}

fn handle_new(name: &str) -> Result<()> {
    let blueprint_path = Blueprints::path(name)?;
    ensure!(
        !blueprint_path.exists(),
        "blueprint '{name}' already exists"
    );

    if let Some(parent) = blueprint_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(
        &blueprint_path,
        "-- Write your blueprint here.\n-- Example: fs.write(\"README.md\", \"# New project\\n\")\n",
    )
    .with_context(|| format!("could not write blueprint '{name}'"))?;

    open_blueprint_in_editor(&blueprint_path)?;
    println!("Created blueprint '{name}'");
    Ok(())
}

fn handle_edit(name: &str) -> Result<()> {
    let blueprint_path = Blueprints::path(name)?;
    ensure!(blueprint_path.exists(), "blueprint '{name}' not found");

    open_blueprint_in_editor(&blueprint_path)?;
    Ok(())
}

fn handle_list() -> Result<()> {
    let blueprints = Blueprints::load_from_path(&platform::blueprints_dir())?;
    let mut blueprints_vec = blueprints.get_blueprints().to_vec();
    blueprints_vec.sort();

    if blueprints_vec.is_empty() {
        println!("No blueprints found.");
        return Ok(());
    }

    print_title!("Your blueprints");
    for blueprint in blueprints_vec {
        println!(" {blueprint}");
    }
    Ok(())
}

fn handle_check(name: &str) -> Result<()> {
    let blueprint_code =
        Blueprints::read(name).with_context(|| format!("could not read blueprint '{name}'"))?;
    let file_name = Blueprints::path(name)?
        .file_name()
        .expect("blueprint path always ends with a file name")
        .to_string_lossy()
        .to_string();

    BlueprintEngine::init(Path::new("."), file_name, "check", true)
        .and_then(|engine| engine.check(&blueprint_code))
        .map_err(|error| anyhow!(error.to_string()))
        .with_context(|| format!("could not check blueprint '{name}'"))?;

    println!("Blueprint '{name}' is valid");

    Ok(())
}

fn handle_remove(name: &str) -> Result<()> {
    let blueprint_path = Blueprints::path(name)?;
    ensure!(blueprint_path.exists(), "blueprint '{name}' not found");

    fs::remove_file(blueprint_path)
        .with_context(|| format!("could not remove blueprint '{name}'"))?;
    println!("Removed blueprint '{name}'");
    Ok(())
}

fn open_blueprint_in_editor(blueprint_path: &Path) -> Result<()> {
    let config = Config::load(platform::config_file())?;
    let profile = config.get_profile(&config.options.current_profile)?;
    if profile.editor.is_empty() {
        bail!("editor program name is not set in the configuration file.");
    }

    let mut editor_args = profile.editor_args.clone();
    editor_args.push(blueprint_path.to_string_lossy().to_string());

    let launch_options = LaunchOptions {
        program: &profile.editor,
        args: editor_args,
        cwd: None,
        fork_mode: profile.editor_fork_mode,
        quiet: false,
        env: None,
    };

    launch_program(launch_options)
        .with_context(|| format!("could not open blueprint '{}'", blueprint_path.display()))
}

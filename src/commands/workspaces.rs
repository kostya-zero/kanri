use std::{fs, path::Path};

use crate::{cli::WorkspacesAddCommand, commands::workspaces, config::Config, platform};
use anyhow::{Result, bail};

pub fn handle_add(args: WorkspacesAddCommand) -> Result<()> {
    let mut config = Config::load(platform::config_file())?;
    if config.workspaces.contains_key(&args.name) {
        bail!("workspace '{}' already exists", args.name)
    }

    let absolute_path = fs::canonicalize(&args.path)?;
    let workspace_path = Path::new(&absolute_path);
    config.workspaces.insert(
        args.name.clone(),
        workspace_path.to_string_lossy().to_string(),
    );
    config.save(platform::config_file())?;
    println!("Added workspace '{}'", args.name);
    Ok(())
}

pub fn handle_list() -> Result<()> {
    let config = Config::load(platform::config_file())?;
    for workspace in config.workspaces.keys() {
        println!("{workspace}");
    }
    Ok(())
}

pub fn handle_remove(name: &str) -> Result<()> {
    let mut config = Config::load(platform::config_file())?;
    if !config.workspaces.contains_key(name) {
        bail!("workspace '{name}' not found");
    }
    config.workspaces.swap_remove(name);
    config.save(platform::config_file())?;
    println!("Removed workspace '{}'", name);
    Ok(())
}

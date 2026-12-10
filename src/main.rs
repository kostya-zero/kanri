use std::{fs, process::ExitCode};

use anyhow::{Context, Result};
use clap::Parser;
use colored::Colorize;
use kanri::{
    cli::{Cli, Commands, ConfigCommands, ProfilesCommands, WorkspacesCommands},
    commands::{blueprints, config, profiles, root, workspaces},
    config::Config,
    platform,
};

fn check_env() -> Result<()> {
    let config_path = platform::config_file();
    if !config_path.exists() {
        let default_config: Config = Config::default();
        default_config.save(&config_path).with_context(|| {
            format!(
                "could not create configuration file '{}'",
                config_path.display()
            )
        })?;
    }

    let blueprints_dir = platform::blueprints_dir();
    if !blueprints_dir.exists() {
        fs::create_dir_all(&blueprints_dir).with_context(|| {
            format!(
                "could not create blueprints directory '{}'",
                blueprints_dir.display()
            )
        })?;
    }

    Ok(())
}

const KANRI_BUILD_MODE: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};

const KANRI_VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_version() {
    println!("kanri {KANRI_VERSION} {KANRI_BUILD_MODE}");
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.version {
        print_version();
        return ExitCode::SUCCESS;
    }

    if let Err(error) = run(cli.cmd) {
        eprintln!("{} {error}", "error:".bright_red().bold());
        for cause in error.chain().skip(1) {
            for line in cause.to_string().lines() {
                eprintln!("  {line}");
            }
        }
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn run(command: Option<Commands>) -> Result<()> {
    check_env()?;
    let Some(command) = command else {
        return Ok(());
    };

    match command {
        Commands::New(args) => root::handle_new(args),
        Commands::Clone(args) => root::handle_clone(args),
        Commands::Open(args) => root::handle_open(args),
        Commands::List(args) => root::handle_list(args),
        Commands::Rename(args) => root::handle_rename(args),
        Commands::Remove(args) => root::handle_remove(args),
        Commands::Blueprints { command } => blueprints::handle(command),
        Commands::Config { command } => match command {
            ConfigCommands::Path => config::handle_path(),
            ConfigCommands::Edit => config::handle_edit(),
            ConfigCommands::Reset(args) => config::handle_reset(args),
        },
        Commands::Profiles { command } => match command {
            ProfilesCommands::New(args) => profiles::handle_new(args),
            ProfilesCommands::Set { name } => profiles::handle_set(&name),
            ProfilesCommands::Get { name } => profiles::handle_get(&name),
            ProfilesCommands::List => profiles::handle_list(),
            ProfilesCommands::Remove(args) => profiles::handle_remove(args),
        },
        Commands::Workspaces { command } => match command {
            WorkspacesCommands::Add(args) => workspaces::handle_add(args),
            WorkspacesCommands::List => workspaces::handle_list(),
            WorkspacesCommands::Remove { name } => workspaces::handle_remove(&name),
        },
        Commands::Zen => root::handle_zen(),
    }
}

use anyhow::{Result, bail};
use colored::Colorize;

use crate::{
    cli::{ProfilesNewArgs, ProfilesRemoveArgs},
    config::{Config, Profile, fork_editor_program},
    platform, print_title,
};

pub fn handle_new(args: ProfilesNewArgs) -> Result<()> {
    let config_path = platform::config_file();
    let mut config = Config::load(&config_path)?;

    if config.is_profile_exist(&args.name) {
        bail!("profile '{}' already exists", args.name);
    }

    let (editor, editor_args, editor_fork_mode) = match fork_editor_program(&args.editor) {
        Some(program) => (program, vec![".".to_string()], true),
        None => (args.editor, Vec::new(), args.fork_editor),
    };

    let profile = Profile {
        editor,
        editor_fork_mode,
        editor_args,
        shell: args.shell,
    };

    config.profiles.insert(args.name.clone(), profile);
    config.save(config_path)?;

    println!("Created profile '{}'", args.name);
    Ok(())
}

pub fn handle_set(name: &str) -> Result<()> {
    let config_path = platform::config_file();
    let mut config = Config::load(&config_path)?;

    if !config.is_profile_exist(name) {
        bail!("profile '{name}' not found");
    }

    config.options.current_profile = name.to_string();
    config.save(config_path)?;

    println!("Switched to profile '{name}'");

    Ok(())
}

pub fn handle_list() -> Result<()> {
    let config = Config::load(platform::config_file())?;
    let profiles = config.profiles.keys();

    print_title!("Your profiles");
    for i in profiles {
        println!(
            "  {i} {}",
            if config.options.current_profile == *i {
                "(current)".dimmed()
            } else {
                "".into()
            }
        );
    }

    Ok(())
}

pub fn handle_get(name: &str) -> Result<()> {
    let config = Config::load(platform::config_file())?;
    let profile = config.get_profile(name)?;

    print_title!("Profile");
    // There should be a better way to display it.
    println!("  {}: {}", "Editor".bold(), profile.editor);
    println!("  {}: {}", "Shell".bold(), profile.shell);
    Ok(())
}

pub fn handle_remove(args: ProfilesRemoveArgs) -> Result<()> {
    let config_path = platform::config_file();
    let mut config = Config::load(&config_path)?;

    if !config.is_profile_exist(&args.name) {
        bail!("profile '{}' not found", args.name);
    }

    if config.options.current_profile == args.name {
        bail!(
            "switch to another profile before removing active profile '{}'",
            args.name
        );
    }

    if !args.yes {
        bail!("pass `--yes` to confirm profile removal.");
    }

    config.profiles.shift_remove(&args.name);
    config.save(&config_path)?;
    println!("Removed profile '{}'", args.name);

    Ok(())
}

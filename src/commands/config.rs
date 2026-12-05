use anyhow::{Result, bail};

use crate::{
    cli::ConfigResetArgs,
    config::Config,
    platform, print_done,
    program::{LaunchOptions, launch_program},
};

pub fn handle_path() -> Result<()> {
    println!("{}", platform::config_file().display());
    Ok(())
}

pub fn handle_edit() -> Result<()> {
    let path = platform::config_file();
    let config = Config::load(&path).unwrap_or_default();
    let profile = config.get_profile(&config.options.current_profile)?;
    let editor = profile.editor.clone();
    if editor.is_empty() {
        bail!("Editor program name is not set in the configuration file.");
    }

    let mut editor_args = profile.editor_args.clone();
    editor_args.push(path.to_string_lossy().to_string());

    let launch_options = LaunchOptions {
        program: &editor,
        args: editor_args,
        fork_mode: profile.editor_fork_mode,
        quiet: false,
        cwd: None,
        env: None,
    };

    Ok(launch_program(launch_options)?)
}

pub fn handle_reset(args: ConfigResetArgs) -> Result<()> {
    let path = platform::config_file();
    let mut config = Config::load(&path).unwrap_or_default();
    if !args.yes {
        bail!("Pass `--yes` to confirm configuration reset.");
    }
    config.reset();
    config.save(path)?;
    print_done!("Configuration has been reseted.");
    Ok(())
}

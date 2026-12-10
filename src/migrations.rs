use std::path::Path;

use crate::config::ConfigError;

pub fn migrate_config(value: &mut toml::Value) -> Result<bool, ConfigError> {
    let version = value
        .get("version")
        .and_then(toml::Value::as_str)
        .unwrap_or("1");

    match version {
        "1" => {
            migrate_v1_to_v2(value)?;
            migrate_v2_to_v3(value)?;
            Ok(true)
        }
        "2" => {
            migrate_v2_to_v3(value)?;
            Ok(true)
        }
        "3" => Ok(false),
        _ => Err(ConfigError::BadConfiguration(format!(
            "unknown configuration version: {}",
            version
        ))),
    }
}

fn migrate_v1_to_v2(value: &mut toml::Value) -> Result<(), ConfigError> {
    let root = value.as_table_mut().ok_or_else(|| {
        ConfigError::BadConfiguration("configuration root must be a table".to_string())
    })?;

    if let Some(profiles) = root.get_mut("profiles").and_then(toml::Value::as_table_mut) {
        for (_, profile) in profiles {
            if let Some(profile_table) = profile.as_table_mut() {
                profile_table.remove("shell_args");
            }
        }
    }

    root.insert("version".to_string(), toml::Value::String("2".to_string()));

    Ok(())
}

fn migrate_v2_to_v3(value: &mut toml::Value) -> Result<(), ConfigError> {
    let root = value.as_table_mut().ok_or_else(|| {
        ConfigError::BadConfiguration("configuration root must be a table".to_string())
    })?;

    if let Some(projects_directory) = root
        .get_mut("options")
        .and_then(toml::Value::as_table_mut)
        .and_then(|options| options.remove("projects_directory"))
    {
        let path = projects_directory.as_str().ok_or_else(|| {
            ConfigError::BadConfiguration("options.projects_directory must be a string".to_owned())
        })?;
        let workspace_name = Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("projects");
        let mut workspaces = toml::Table::new();
        workspaces.insert(workspace_name.to_owned(), projects_directory);
        root.insert("workspaces".to_owned(), toml::Value::Table(workspaces));
    }

    root.remove("autocomplete");
    root.remove("recent");
    root.insert("version".to_string(), toml::Value::String("3".to_string()));
    Ok(())
}

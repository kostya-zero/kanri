use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use crate::program::{LaunchOptions, ProgramError, launch_program};
use indexmap::IndexMap;
use thiserror::Error;

/// Represents errors that can occur in the Workspace operations.
#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("Name is already taken.")]
    AlreadyExists,

    #[error("Directory with projects is not found.")]
    DirectoryNotFound,

    #[error("Not enough permission to access directory with projects.")]
    PermissionDenied,

    #[error("Provided path is not a directory.")]
    NotADirectory,

    #[error("Project not found.")]
    ProjectNotFound,

    #[error("Invalid path to the projects directory: {0}.")]
    InvalidPath(String),

    #[error("Failed to clone repository: {source}")]
    CloneFailed { source: ProgramError },

    #[error("Project name cannot be empty.")]
    NameIsEmpty,

    #[error("Project name contains invalid characters.")]
    IllegalCharacter,

    #[error("This name is not allowed.")]
    IllegalName,

    #[error("Project name cannot be a reserved name on Windows.")]
    WindowsReservedName,

    #[error("An unexpected I/O error occurred: {source}")]
    IoError {
        #[from]
        source: std::io::Error,
    },
}

const IGNORED_NAMES: [&str; 7] = [
    ".",
    "..",
    "$RECYCLE.BIN",
    "System Volume Information",
    "msdownld.tmp",
    ".Trash-1000",
    "-",
];

fn validate_project_name(name: &str) -> Result<(), WorkspaceError> {
    if name.is_empty() {
        return Err(WorkspaceError::NameIsEmpty);
    }

    if name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(WorkspaceError::IllegalCharacter);
    }

    if IGNORED_NAMES.iter().any(|r| name.eq_ignore_ascii_case(r)) {
        return Err(WorkspaceError::IllegalName);
    }

    // One more check for Windows
    #[cfg(windows)]
    {
        let reserved = [
            "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
            "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
        ];
        if reserved.iter().any(|r| name.eq_ignore_ascii_case(r)) {
            return Err(WorkspaceError::WindowsReservedName);
        }
    }

    Ok(())
}

/// An options struct for cloning a repository using Git.
#[derive(Clone, Default)]
pub struct CloneOptions {
    pub remote: String,
    pub branch: Option<String>,
    pub name: Option<String>,
}

/// The Workspace struct manages a collection of projects in a specified directory.
pub struct Workspace {
    projects: IndexMap<String, PathBuf>,
    base_path: PathBuf,
}

impl Workspace {
    /// Makes a new Workspace instance.
    pub fn new(path: impl AsRef<Path>, display_hidden: bool) -> Result<Self, WorkspaceError> {
        let path = path.as_ref();
        if !path.is_dir() {
            return Err(WorkspaceError::InvalidPath(
                path.to_string_lossy().to_string(),
            ));
        }
        let projects = Self::collect_projects(path, display_hidden)?;

        Ok(Self {
            projects,
            base_path: path.to_path_buf(),
        })
    }

    /// Collects projects from the specified directory path.
    pub fn collect_projects(
        path: &Path,
        display_hidden: bool,
    ) -> Result<IndexMap<String, PathBuf>, WorkspaceError> {
        let dir_entries = match fs::read_dir(path) {
            Ok(d) => d,
            Err(e) => match e.kind() {
                ErrorKind::NotFound => return Err(WorkspaceError::DirectoryNotFound),
                ErrorKind::PermissionDenied => return Err(WorkspaceError::PermissionDenied),
                ErrorKind::NotADirectory => return Err(WorkspaceError::NotADirectory),
                _ => return Err(WorkspaceError::IoError { source: e }),
            },
        };

        let mut projects: IndexMap<String, PathBuf> = IndexMap::new();

        // A single unreadable entry shouldn't hide every other project.
        for entry in dir_entries.flatten() {
            let name = entry.file_name();
            let name_string = name.to_string_lossy();

            if Self::is_valid_project(&entry, &name_string, display_hidden) {
                projects.insert(name_string.to_string(), entry.path());
            }
        }

        Ok(projects)
    }

    /// Checks if a directory entry is a valid project.
    fn is_valid_project(entry: &fs::DirEntry, name: &str, display_hidden: bool) -> bool {
        if !display_hidden && name.starts_with('.') {
            return false;
        }

        entry.path().is_dir() && !IGNORED_NAMES.contains(&name)
    }

    /// Clones a Git repository into the workspace.
    #[must_use = "result may indicate clone failure"]
    pub fn clone(&self, options: &CloneOptions) -> Result<(), WorkspaceError> {
        let mut args = vec!["clone".to_string(), options.remote.clone()];

        if let Some(name) = &options.name {
            args.push(name.to_owned());
        }

        if let Some(branch) = &options.branch {
            args.push("-b".to_string());
            args.push(branch.to_owned());
        }

        let launch_options = LaunchOptions {
            program: "git",
            args,
            cwd: Some(&self.base_path),
            fork_mode: false,
            quiet: false,
            env: None,
        };

        launch_program(launch_options).map_err(|e| WorkspaceError::CloneFailed { source: e })
    }

    /// Creates a new project directory in the workspace.
    pub fn create(&mut self, name: &str) -> Result<(), WorkspaceError> {
        validate_project_name(name)?;

        let path = self.base_path.join(name);
        if path.exists() {
            return Err(WorkspaceError::AlreadyExists);
        }

        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) => match e.kind() {
                ErrorKind::AlreadyExists => return Err(WorkspaceError::AlreadyExists),
                ErrorKind::PermissionDenied => return Err(WorkspaceError::PermissionDenied),
                _ => return Err(WorkspaceError::IoError { source: e }),
            },
        };

        self.projects.insert(name.to_string(), path);
        Ok(())
    }

    /// Deletes a project directory from the workspace.
    pub fn delete(&mut self, name: &str) -> Result<(), WorkspaceError> {
        if !self.projects.contains_key(name) {
            return Err(WorkspaceError::ProjectNotFound);
        }
        fs::remove_dir_all(self.base_path.join(name))?;
        self.projects.retain(|k, _| k != name);
        Ok(())
    }

    /// Checks if a project with the given name exists in the workspace.
    pub fn contains(&self, name: &str) -> bool {
        self.projects.contains_key(name)
    }

    /// Returns a vector of all project names in the workspace.
    pub fn get_names(&self) -> Vec<&String> {
        self.projects.keys().collect()
    }

    /// Retrieves a project by name.
    pub fn get(&self, name: &str) -> Option<&PathBuf> {
        self.projects.get(name)
    }

    /// Returns a reference to a map of all projects in the workspace.
    pub fn get_all(&self) -> &IndexMap<String, PathBuf> {
        &self.projects
    }

    /// Checks if the workspace has no projects.
    pub fn is_empty(&self) -> bool {
        self.projects.is_empty()
    }

    /// Renames a project in the workspace.
    pub fn rename(&mut self, old_name: &str, new_name: &str) -> Result<(), WorkspaceError> {
        validate_project_name(new_name)?;

        let old_path = self.base_path.join(old_name);
        if !old_path.exists() {
            return Err(WorkspaceError::ProjectNotFound);
        }

        let new_path = self.base_path.join(new_name);
        if new_path.exists() {
            return Err(WorkspaceError::AlreadyExists);
        }

        match fs::rename(old_path, &new_path) {
            Ok(()) => {}
            Err(e) => match e.kind() {
                ErrorKind::PermissionDenied => return Err(WorkspaceError::PermissionDenied),
                _ => return Err(WorkspaceError::IoError { source: e }),
            },
        };

        // Using swap_remove because I dont think it will matter not only in tests.
        self.projects.swap_remove(old_name);
        self.projects.insert(new_name.to_string(), new_path);

        Ok(())
    }
}

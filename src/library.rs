use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use crate::program::{LaunchOptions, ProgramError, launch_program};
use indexmap::IndexMap;
use thiserror::Error;

/// Represents errors that can occur in the Library operations.
#[derive(Debug, Error)]
pub enum LibraryError {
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

    #[error("Workspace not found.")]
    WorkspaceNotFound,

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

fn validate_project_name(name: &str) -> Result<(), LibraryError> {
    if name.is_empty() {
        return Err(LibraryError::NameIsEmpty);
    }

    if name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(LibraryError::IllegalCharacter);
    }

    if IGNORED_NAMES.iter().any(|r| name.eq_ignore_ascii_case(r)) {
        return Err(LibraryError::IllegalName);
    }

    // One more check for Windows
    #[cfg(windows)]
    {
        let reserved = [
            "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
            "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
        ];
        if reserved.iter().any(|r| name.eq_ignore_ascii_case(r)) {
            return Err(LibraryError::WindowsReservedName);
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

pub struct Workspace {
    path: PathBuf,
    projects: IndexMap<String, PathBuf>,
}

/// Manages projects across named workspaces.
pub struct Library {
    workspaces: IndexMap<String, Workspace>,
}

impl Library {
    /// Makes a new Library instance.
    pub fn new(
        workspaces: &IndexMap<String, String>,
        display_hidden: bool,
    ) -> Result<Self, LibraryError> {
        let mut loaded_workspaces = IndexMap::new();
        for (name, workspace_path) in workspaces {
            let path = PathBuf::from(workspace_path);
            if !path.is_dir() {
                return Err(LibraryError::InvalidPath(
                    path.to_string_lossy().to_string(),
                ));
            }
            let projects = Self::collect_projects(&path, display_hidden)?;
            loaded_workspaces.insert(name.to_owned(), Workspace { path, projects });
        }

        Ok(Self {
            workspaces: loaded_workspaces,
        })
    }

    /// Collects projects from the specified directory path.
    pub fn collect_projects(
        path: &Path,
        display_hidden: bool,
    ) -> Result<IndexMap<String, PathBuf>, LibraryError> {
        let dir_entries = match fs::read_dir(path) {
            Ok(d) => d,
            Err(e) => match e.kind() {
                ErrorKind::NotFound => return Err(LibraryError::DirectoryNotFound),
                ErrorKind::PermissionDenied => return Err(LibraryError::PermissionDenied),
                ErrorKind::NotADirectory => return Err(LibraryError::NotADirectory),
                _ => return Err(LibraryError::IoError { source: e }),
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

    /// Clones a Git repository into the specified workspace.
    pub fn clone(&self, workspace: &str, options: &CloneOptions) -> Result<(), LibraryError> {
        let workspace = self
            .get_workspace(workspace)
            .ok_or(LibraryError::WorkspaceNotFound)?;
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
            cwd: Some(&workspace.path),
            fork_mode: false,
            quiet: false,
            env: None,
        };

        launch_program(launch_options).map_err(|e| LibraryError::CloneFailed { source: e })
    }

    /// Creates a new project directory in the specified workspace.
    pub fn create(&mut self, workspace: &str, name: &str) -> Result<(), LibraryError> {
        let workspace = self
            .get_workspace_mut(workspace)
            .ok_or(LibraryError::WorkspaceNotFound)?;
        validate_project_name(name)?;

        let path = workspace.path.join(name);
        if path.exists() {
            return Err(LibraryError::AlreadyExists);
        }

        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) => match e.kind() {
                ErrorKind::AlreadyExists => return Err(LibraryError::AlreadyExists),
                ErrorKind::PermissionDenied => return Err(LibraryError::PermissionDenied),
                _ => return Err(LibraryError::IoError { source: e }),
            },
        };

        workspace.projects.insert(name.to_string(), path);
        Ok(())
    }

    pub fn get_workspace(&self, name: &str) -> Option<&Workspace> {
        self.workspaces.get(name)
    }

    pub fn get_workspace_mut(&mut self, name: &str) -> Option<&mut Workspace> {
        self.workspaces.get_mut(name)
    }

    pub fn get_workspaces(&self) -> &IndexMap<String, Workspace> {
        &self.workspaces
    }

    pub fn get_project(&self, workspace: &str, name: &str) -> Result<&PathBuf, LibraryError> {
        let ws = self
            .workspaces
            .get(workspace)
            .ok_or(LibraryError::WorkspaceNotFound)?;
        let project = ws.projects.get(name).ok_or(LibraryError::ProjectNotFound)?;
        Ok(project)
    }

    /// Deletes a project directory from the specified workspace.
    pub fn delete(&mut self, workspace: &str, name: &str) -> Result<(), LibraryError> {
        let workspace = self
            .get_workspace_mut(workspace)
            .ok_or(LibraryError::WorkspaceNotFound)?;
        let path = workspace.get(name).ok_or(LibraryError::ProjectNotFound)?;
        fs::remove_dir_all(path)?;
        workspace.projects.shift_remove(name);
        Ok(())
    }

    /// Renames a project in the specified workspace.
    pub fn rename(
        &mut self,
        workspace: &str,
        old_name: &str,
        new_name: &str,
    ) -> Result<(), LibraryError> {
        let workspace = self
            .get_workspace_mut(workspace)
            .ok_or(LibraryError::WorkspaceNotFound)?;
        validate_project_name(new_name)?;

        let old_path = workspace
            .get(old_name)
            .ok_or(LibraryError::ProjectNotFound)?;
        let new_path = workspace.path.join(new_name);
        if new_path.exists() {
            return Err(LibraryError::AlreadyExists);
        }

        match fs::rename(old_path, &new_path) {
            Ok(()) => {}
            Err(e) => match e.kind() {
                ErrorKind::NotFound => return Err(LibraryError::ProjectNotFound),
                ErrorKind::PermissionDenied => return Err(LibraryError::PermissionDenied),
                _ => return Err(LibraryError::IoError { source: e }),
            },
        };

        workspace.projects.shift_remove(old_name);
        workspace.projects.insert(new_name.to_string(), new_path);

        Ok(())
    }
}

impl Workspace {
    /// Checks if a project with the given name exists in the workspace.
    pub fn contains(&self, name: &str) -> bool {
        self.projects.contains_key(name)
    }

    /// Returns all project names in the workspace.
    pub fn get_names(&self) -> Vec<&String> {
        self.projects.keys().collect()
    }

    /// Retrieves a project by name.
    pub fn get(&self, name: &str) -> Option<&PathBuf> {
        self.projects.get(name)
    }

    /// Returns a reference to the workspace's project map.
    pub fn get_all(&self) -> &IndexMap<String, PathBuf> {
        &self.projects
    }

    /// Checks if the workspace has no projects.
    pub fn is_empty(&self) -> bool {
        self.projects.is_empty()
    }
}

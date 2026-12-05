use crate::{
    library::{Library, LibraryError},
    tests::TestContext,
};
use indexmap::{IndexMap, indexmap};
use rstest::*;
use std::{fs, path::Path};

const WORKSPACE: &str = "test";

fn workspaces(path: &Path) -> IndexMap<String, String> {
    indexmap! { WORKSPACE.to_owned() => path.to_string_lossy().into_owned() }
}

#[fixture]
fn context() -> TestContext {
    TestContext::setup()
}

#[rstest]
fn test_library_new(context: TestContext) {
    let library = Library::new(&workspaces(context.path()), false).unwrap();
    assert!(library.get_workspace(WORKSPACE).unwrap().is_empty());
    assert!(context.path().exists());
    assert!(matches!(
        Library::new(&workspaces(&context.path().join("missing")), false),
        Err(LibraryError::InvalidPath(_))
    ));
}

#[rstest]
fn test_library_create_project(context: TestContext) {
    let mut library = Library::new(&workspaces(context.path()), false).unwrap();

    assert!(library.create(WORKSPACE, "new_project").is_ok());
    assert!(context.path().join("new_project").is_dir());
    assert!(matches!(
        library.create(WORKSPACE, "new_project"),
        Err(LibraryError::AlreadyExists)
    ));
}

#[rstest]
fn test_library_contains(context: TestContext) {
    fs::create_dir(context.path().join("test_project")).unwrap();

    let library = Library::new(&workspaces(context.path()), false).unwrap();
    let workspace = library.get_workspace(WORKSPACE).unwrap();
    assert!(workspace.contains("test_project"));
    assert!(!workspace.contains("non_existent_project"));
}

#[rstest]
fn test_library_get(context: TestContext) {
    let project_path = context.path().join("test_project");
    fs::create_dir(&project_path).unwrap();

    let library = Library::new(&workspaces(context.path()), false).unwrap();
    assert_eq!(
        library.get_project(WORKSPACE, "test_project").unwrap(),
        &project_path
    );
    assert!(matches!(
        library.get_project(WORKSPACE, "non_existent_project"),
        Err(LibraryError::ProjectNotFound)
    ));
}

#[rstest]
fn test_hidden_projects(context: TestContext) {
    fs::create_dir(context.path().join("visible_project")).unwrap();
    fs::create_dir(context.path().join(".hidden_project")).unwrap();

    let workspaces = workspaces(context.path());
    let library = Library::new(&workspaces, false).unwrap();
    let workspace = library.get_workspace(WORKSPACE).unwrap();
    assert!(workspace.contains("visible_project"));
    assert!(!workspace.contains(".hidden_project"));

    let library_with_hidden = Library::new(&workspaces, true).unwrap();
    let workspace = library_with_hidden.get_workspace(WORKSPACE).unwrap();
    assert!(workspace.contains("visible_project"));
    assert!(workspace.contains(".hidden_project"));
}

#[rstest]
fn test_library_rename(context: TestContext) {
    let mut library = Library::new(&workspaces(context.path()), false).unwrap();
    library.create(WORKSPACE, "test").unwrap();

    library.rename(WORKSPACE, "test", "new_test").unwrap();
    let new_path = context.path().join("new_test");
    assert!(new_path.is_dir());
    assert!(!context.path().join("test").exists());
    assert_eq!(
        library.get_project(WORKSPACE, "new_test").unwrap(),
        &new_path
    );
    assert!(matches!(
        library.get_project(WORKSPACE, "test"),
        Err(LibraryError::ProjectNotFound)
    ));
}

#[rstest]
fn test_context_cleanup() {
    let temp_path;
    {
        let context = TestContext::setup();
        temp_path = context.path().to_path_buf();
        fs::write(context.path().join("test.txt"), "test").unwrap();
        assert!(temp_path.exists());
    }

    assert!(!temp_path.exists());
}

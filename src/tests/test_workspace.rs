use crate::{
    tests::TestContext,
    workspace::{Workspace, WorkspaceError},
};
use rstest::*;
use std::{fs, path::PathBuf};

#[fixture]
fn context() -> TestContext {
    TestContext::setup()
}

#[rstest]
fn test_workspace_new(context: TestContext) {
    let workspace = Workspace::new(context.path(), false).unwrap();
    assert!(workspace.is_empty());
    assert!(context.path().exists());
    assert!(matches!(
        Workspace::new(PathBuf::from("/non/existent/path"), false),
        Err(WorkspaceError::InvalidPath(_))
    ));
}

#[rstest]
fn test_workspace_create_project(context: TestContext) {
    let mut workspace = Workspace::new(context.path(), false).unwrap();

    assert!(workspace.create("new_project").is_ok());
    assert!(context.path().join("new_project").exists());
    assert!(matches!(
        workspace.create("new_project"),
        Err(WorkspaceError::AlreadyExists)
    ));
}

#[rstest]
fn test_workspace_contains(context: TestContext) {
    fs::create_dir(context.path().join("test_project")).unwrap();

    let workspace = Workspace::new(context.path(), false).unwrap();
    assert!(workspace.contains("test_project"));
    assert!(!workspace.contains("non_existent_project"));
}

#[rstest]
fn test_workspace_get(context: TestContext) {
    fs::create_dir(context.path().join("test_project")).unwrap();

    let workspace = Workspace::new(context.path(), false).unwrap();
    assert!(workspace.get("test_project").is_some());
    assert!(workspace.get("non_existent_project").is_none());
}

#[rstest]
fn test_hidden_projects(context: TestContext) {
    fs::create_dir(context.path().join("visible_project")).unwrap();
    fs::create_dir(context.path().join(".hidden_project")).unwrap();

    let workspace = Workspace::new(context.path(), false).unwrap();
    assert!(workspace.contains("visible_project"));
    assert!(!workspace.contains(".hidden_project"));

    let workspace_with_hidden = Workspace::new(context.path(), true).unwrap();
    assert!(workspace_with_hidden.contains("visible_project"));
    assert!(workspace_with_hidden.contains(".hidden_project"));
}

#[test]
fn test_workspace_rename() {
    let context = TestContext::setup();
    let path = context.path().to_path_buf();

    let mut workspace = Workspace::new(&path, false).unwrap();
    workspace.create("test").unwrap();
    assert!(workspace.get("test").is_some());

    workspace.rename("test", "new_test").unwrap();
    assert!(workspace.get("new_test").is_some());
    assert!(workspace.get("test").is_none());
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

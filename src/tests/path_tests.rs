mod common;
use common::make_test_vfs;
#[test]
fn split_root() {
    let comps = split_path("/").unwrap();
    assert!(comps.is_empty());
}
#[test]
fn split_reject_relative() {
    assert!(matches!(split_path("a/b"), Err(VfsError::InvalidPath)));
}
#[test]
fn split_reject_dot() {
    assert!(matches!(split_path("/a/./b"), Err(VfsError::InvalidPath)));
}
#[test]
fn split_reject_dotdot() {
    assert!(matches!(split_path("/a/../b"), Err(VfsError::InvalidPath)));
}
#[test]
fn split_reject_nul() {
    assert!(matches!(split_path("/a\0b"), Err(VfsError::InvalidPath)));
}
#[test]
fn resolve_root() {
    let mut vfs = make_test_vfs();
    let inode = vfs.resolve_path("/").unwrap();
    assert_eq!(inode, 1);
}
#[test]
fn resolve_nonexistent() {
    let mut vfs = make_test_vfs();
    let err = vfs.resolve_path("/nu_exista").unwrap_err();
    assert!(matches!(err, VfsError::NotFound(_)));
}
#[test]
fn resolve_nested_directories() {
    let mut vfs = make_test_vfs();
    vfs.create_dir("/a").unwrap();
    vfs.create_dir("/a/b").unwrap();
    vfs.create_dir("/a/b/c").unwrap();
    let inode = vfs.resolve_path("/a/b/c").unwrap();
    assert_ne!(inode, 1);
}
#[test]
fn resolve_path_through_file_fails() {
    let mut vfs = make_test_vfs();
    vfs.create("/file").unwrap();
    let err = vfs.resolve_path("/file/x").unwrap_err();
    assert!(matches!(err, VfsError::NotADirectory));
}
#[test]
fn resolve_parent_nested() {
    let mut vfs = make_test_vfs();
    vfs.create_dir("/a").unwrap();
    vfs.create_dir("/a/b").unwrap();
    let (parent, name) = vfs.resolve_parent("/a/b/c").unwrap();
    let parent_inode = vfs.resolve_path("/a/b").unwrap();
    assert_eq!(parent, parent_inode);
    assert_eq!(name, "c");
}

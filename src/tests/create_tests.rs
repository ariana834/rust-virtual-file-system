mod common;
use common::make_test_vfs;
#[test]
fn create_dir_in_root() {
    let mut vfs = make_test_vfs();
    vfs.create_dir("/a").unwrap();
    let inode = vfs.resolve_path("/a").unwrap();
    assert_ne!(inode, 1);
}
#[test]
fn create_file_in_root() {
    let mut vfs = make_test_vfs();
    vfs.create("/file.txt").unwrap();
    let inode = vfs.resolve_path("/file.txt").unwrap();
    let inode = vfs.storage.read_inode(inode).unwrap();
    assert!(inode.is_file());
}
#[test]
fn mkdir_inside_file_fails() {
    let mut vfs = make_test_vfs();
    vfs.create("/file").unwrap();
    let err = vfs.create_dir("/file/dir").unwrap_err();
    assert!(matches!(err, VfsError::NotADirectory));
}
#[test]
fn create_mixed_tree() {
    let mut vfs = make_test_vfs();
    vfs.create_dir("/rs").unwrap();
    vfs.create_dir("/rs/src").unwrap();
    vfs.create("/rs/src/main.rs").unwrap();
    vfs.create("/rs/src/lib.rs").unwrap();
    let main = vfs.resolve_path("/rs/src/main.rs").unwrap();
    let inode = vfs.storage.read_inode(main).unwrap();
    assert!(inode.is_file());
}

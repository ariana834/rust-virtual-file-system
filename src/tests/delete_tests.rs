mod common;
use common::make_test_vfs;
#[test]
fn delete_file() {
    let mut vfs = make_test_vfs();
    vfs.create("/a").unwrap();
    vfs.delete("/a").unwrap();
    assert!(vfs.resolve_path("/a").is_err());
}

#[test]
fn delete_empty_dir() {
    let mut vfs = make_test_vfs();
    vfs.create_dir("/dir").unwrap();
    vfs.delete("/dir").unwrap();
}

#[test]
fn delete_non_empty_dir_fails() {
    let mut vfs = make_test_vfs();
    vfs.create_dir("/dir").unwrap();
    vfs.create("/dir/file").unwrap();

    let err = vfs.delete("/dir").unwrap_err();
    assert!(matches!(err, VfsError::DirectoryNotEmpty));
}

#[test]
fn delete_root_fails() {
    let mut vfs = make_test_vfs();
    assert!(vfs.delete("/").is_err());
}

mod common;
use common::make_test_vfs;
#[test]
fn read_dir_root_empty() {
    let mut vfs = make_test_vfs();

    let entries = vfs.read_dir("/").unwrap();
    assert!(entries.is_empty());
}
#[test]
fn read_dir_with_entries() {
    let mut vfs = make_test_vfs();

    vfs.create_dir("/a").unwrap();
    vfs.create("/f1").unwrap();
    vfs.create("/f2").unwrap();

    let mut entries = vfs.read_dir("/").unwrap();
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].0, "a");
    assert_eq!(entries[1].0, "f1");
    assert_eq!(entries[2].0, "f2");
}
#[test]
fn open_file_ok() {
    let mut vfs = make_test_vfs();

    vfs.create("/file.txt").unwrap();
    let inode_id = vfs.open("/file.txt").unwrap();

    let inode = vfs.storage.read_inode(inode_id).unwrap();
    assert!(inode.is_file());
}
#[test]
fn open_directory_fails() {
    let mut vfs = make_test_vfs();

    vfs.create_dir("/dir").unwrap();
    let err = vfs.open("/dir").unwrap_err();

    assert!(matches!(err, VfsError::NotAFile));
}

mod common;
use common::make_test_vfs;
#[test]
fn metadata_file() {
    let mut vfs = make_test_vfs();
    vfs.create("/file").unwrap();
    let meta = vfs.metadata("/file").unwrap();
    assert!(meta.is_file);
    assert!(!meta.is_dir);
    assert_eq!(meta.size, 0);
}

#[test]
fn metadata_dir() {
    let mut vfs = make_test_vfs();
    vfs.create_dir("/dir").unwrap();
    let meta = vfs.metadata("/dir").unwrap();
    assert!(meta.is_dir);
    assert!(!meta.is_file);
}

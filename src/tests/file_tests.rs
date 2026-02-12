mod common;
use common::make_test_vfs;
#[test]
fn file_write_and_read() {
    let mut vfs = make_test_vfs();
    vfs.create("/a.txt").unwrap();
    {
        let mut f = vfs.open("/a.txt").unwrap();
        f.write_all(b"hello").unwrap();
    }
    let mut f = vfs.open("/a.txt").unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    assert_eq!(s, "hello");
}
#[test]
fn file_seek_and_read() {
    let mut vfs = make_test_vfs();
    vfs.create("/a.txt").unwrap();
    {
        let mut f = vfs.open("/a.txt").unwrap();
        f.write_all(b"abcdef").unwrap();
    }
    let mut f = vfs.open("/a.txt").unwrap();
    f.seek(std::io::SeekFrom::Start(2)).unwrap();
    let mut buf = [0u8; 3];
    let n = f.read(&mut buf).unwrap();
    assert_eq!(n, 3);
    assert_eq!(&buf, b"cde");
}
#[test]
fn file_append() {
    let mut vfs = make_test_vfs();
    vfs.create("/a.txt").unwrap();
    {
        let mut f = vfs.open("/a.txt").unwrap();
        f.write_all(b"hello").unwrap();
        f.seek(std::io::SeekFrom::End(0)).unwrap();
        f.write_all(b" world").unwrap();
    }
    let mut f = vfs.open("/a.txt").unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    assert_eq!(s, "hello world");
}
#[test]
fn delete_frees_inode() {
    let mut vfs = make_test_vfs();
    let sb_before = vfs.storage.superblock;

    vfs.create("/a.txt").unwrap();
    vfs.delete("/a.txt").unwrap();

    let sb_after = vfs.storage.superblock;
    assert_eq!(sb_after.free_inodes, sb_before.free_inodes);
}

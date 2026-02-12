mod common;
use common::make_test_vfs;
#[test]

fn file_write_and_read() {
    let mut vfs = make_test_vfs("test");

    vfs.create_dir("rs").unwrap();
    vfs.create("rs/a.txt").unwrap();
    vfs.create("rs/b.txt").unwrap();
    {
        let mut f1 = vfs.open("rs/a.txt").unwrap();
        let mut f2 = vfs.open("rs/b.txt").unwrap();
        use std::io::Write;
        f1.write_all(b"hello").unwrap();
        f2.write_all(b"world").unwrap();
    }
}

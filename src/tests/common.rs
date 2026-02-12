use my_vfs::storage::Storage;
use my_vfs::vfs::Vfs;
use std::fs;

pub fn make_test_vfs(name: &str) -> Vfs {
    let path = format!("{}.vfs", name);
    let _ = fs::remove_file(&path);
    let storage = Storage::open(&path).unwrap();
    Vfs::new(storage)
}

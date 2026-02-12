use crate::common::make_test_vfs;
use my_vfs::Result;
use std::io::{Read, Write};

#[test]
fn big_file_survives_reopen() -> Result<()> {
    let path = "big_file_test";
    {
        let mut vfs = make_test_vfs(path);
        vfs.create_dir("/data")?;
        vfs.create("/data/big.txt")?;
        let mut file = vfs.open("/data/big.txt")?;
        let big_data = vec![b'A'; 4096 * 3 + 123];
        file.write_all(&big_data)?;
    }
    {
        let mut vfs = make_test_vfs(path);
        let mut file = vfs.open("/data/big.txt")?;
        let mut read_back = Vec::new();
        file.read_to_end(&mut read_back)?;
        assert_eq!(read_back.len(), 4096 * 3 + 123);
        assert!(read_back.iter().all(|&b| b == b'A'));
    }

    Ok(())
}

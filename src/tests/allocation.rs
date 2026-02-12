use crate::common::make_test_vfs;
use my_vfs::Result;
use std::io::{Read, Seek, SeekFrom, Write};

#[test]
fn test_sparse_file() -> Result<()> {
    let mut vfs = make_test_vfs("sparse");
    vfs.create("/sparse.dat")?;
    let mut f = vfs.open("/sparse.dat")?;
    f.seek(SeekFrom::Start(16384))?;
    f.write_all(b"Hello at 16KB")?;
    drop(f);

    let meta = vfs.metadata("/sparse.dat")?;
    assert_eq!(meta.size, 16384 + 13);

    let mut f = vfs.open("/sparse.dat")?;
    let mut buf = vec![0xFFu8; 100];
    f.read_exact(&mut buf)?;
    assert_eq!(buf, vec![0u8; 100]);

    f.seek(SeekFrom::Start(16384))?;
    let mut buf = vec![0u8; 13];
    f.read_exact(&mut buf)?;
    assert_eq!(buf, b"Hello at 16KB");

    let inode_id = vfs.resolve_path("/sparse.dat")?;
    let inode = vfs.storage.read_inode(inode_id)?;
    let allocated = inode.direct_blocks.iter().filter(|&&b| b != 0).count();

    assert_eq!(allocated, 1);
    Ok(())
}
#[test]
fn test_write_across_block_boundary() -> Result<()> {
    let mut vfs = make_test_vfs("crossblock");
    vfs.create("/cross.dat")?;

    let mut f = vfs.open("/cross.dat")?;
    f.seek(SeekFrom::Start((BLOCK_SIZE - 5) as u64))?;
    f.write_all(b"ABCDE12345")?;
    drop(f);
    let meta = vfs.metadata("/cross.dat")?;
    assert_eq!(meta.size, (BLOCK_SIZE + 5) as u64);
    let inode_id = vfs.resolve_path("/cross.dat")?;
    let inode = vfs.storage.read_inode(inode_id)?;
    let allocated = inode.direct_blocks.iter().filter(|&&b| b != 0).count();
    assert_eq!(allocated, 2);
    let mut f = vfs.open("/cross.dat")?;
    let mut buf = vec![0u8; 10];
    f.seek(SeekFrom::Start((BLOCK_SIZE - 5) as u64))?;
    f.read_exact(&mut buf)?;
    assert_eq!(&buf, b"ABCDE12345");
    Ok(())
}
#[test]
fn test_sparse_then_overwrite_inside_block() -> Result<()> {
    let mut vfs = make_test_vfs("sparse_overwrite");
    vfs.create("/file.dat")?;
    let mut f = vfs.open("/file.dat")?;
    f.seek(SeekFrom::Start((BLOCK_SIZE * 3) as u64))?;
    f.write_all(b"HELLO")?;
    drop(f);
    let mut f = vfs.open("/file.dat")?;
    f.seek(SeekFrom::Start((BLOCK_SIZE * 3 + 2) as u64))?;
    f.write_all(b"XX")?;
    drop(f);
    let inode_id = vfs.resolve_path("/file.dat")?;
    let inode = vfs.storage.read_inode(inode_id)?;
    let allocated = inode.direct_blocks.iter().filter(|&&b| b != 0).count();
    assert_eq!(allocated, 1);
    let mut f = vfs.open("/file.dat")?;
    let mut buf = vec![0u8; 5];
    f.seek(SeekFrom::Start((BLOCK_SIZE * 3) as u64))?;
    f.read_exact(&mut buf)?;
    assert_eq!(&buf, b"HEXXO");
    Ok(())
}

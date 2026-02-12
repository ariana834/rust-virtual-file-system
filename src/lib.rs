pub mod bitmap;
pub mod directory;
pub mod error;
pub mod file;
pub mod inode;
pub mod storage;
pub mod superblock;
pub mod vfs;

pub const BLOCK_SIZE: usize = 4096;
pub const INODE_SIZE: usize = 128;
pub const MAX_INODES: usize = 1024;
pub const MAX_DATA_BLOCKS: usize = 2000;
pub const ROOT_INODE: usize = 0;
pub const SUPERBLOCK_SIZE: usize = BLOCK_SIZE;

pub const SUPERBLOCK_BLOCK: u64 = 0;
pub const INODE_BITMAP_BLOCK: u64 = 1;
pub const DATA_BITMAP_BLOCK: u64 = 2;
pub const INODE_TABLE_START_BLOCK: u64 = 3;
pub const DIRECT_BLOCKS: usize = 10;
pub const MAX_FILE_SIZE: u64 = (DIRECT_BLOCKS * BLOCK_SIZE) as u64;
pub use error::{Error, Result};

pub const INODE_TABLE_BLOCKS: u64 = ((INODE_SIZE * MAX_INODES) as u64).div_ceil(BLOCK_SIZE as u64);
pub const DATA_BLOCKS_START_BLOCK: u64 = INODE_TABLE_START_BLOCK + INODE_TABLE_BLOCKS;

pub const VFS_MAGIC: [u8; 4] = *b"VFS!";
pub const VFS_VERSION: u32 = 1;

/*
Block 0      Superblock
Block 1      Inode bitmap
Block 2      Data block bitmap
Block 3..34 Inode table
Block 36..  Data blocks
*/

use crate::{MAX_DATA_BLOCKS, MAX_INODES, SUPERBLOCK_SIZE, VFS_MAGIC};
use zerocopy::{AsBytes, FromBytes, FromZeroes, KnownLayout};

#[repr(C)]
#[derive(Clone, Copy, Debug, AsBytes, FromBytes, FromZeroes, KnownLayout)]
pub struct Superblock {
    pub magic: [u8; 4],
    pub version: u32,
    pub total_inodes: u32,
    pub total_blocks: u32,
    pub free_inodes: u32,
    pub free_blocks: u32,
    pub _padding: [u8; SUPERBLOCK_SIZE - 24],
}
const _: () = assert!(std::mem::size_of::<Superblock>() == SUPERBLOCK_SIZE);
impl Superblock {
    pub fn new() -> Self {
        Self {
            magic: VFS_MAGIC,
            version: 1,
            total_inodes: MAX_INODES as u32,
            total_blocks: MAX_DATA_BLOCKS as u32,
            free_inodes: MAX_INODES as u32 - 1,
            free_blocks: MAX_DATA_BLOCKS as u32 - 1,
            _padding: [0; SUPERBLOCK_SIZE - 24],
        }
    }
}
impl Default for Superblock {
    fn default() -> Self {
        Self::new()
    }
}

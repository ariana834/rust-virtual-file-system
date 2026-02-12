use crate::{DIRECT_BLOCKS, INODE_SIZE};
use zerocopy::{AsBytes, FromBytes, FromZeroes, KnownLayout};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InodeType {
    File = 1,
    Directory = 2,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, AsBytes, FromBytes, FromZeroes, KnownLayout)]
pub struct Inode {
    pub id: u64,
    pub inode_type: u8,
    pub _padding: [u8; 7],
    pub size: u64,
    pub created_at: u64,
    pub modified_at: u64,
    pub parent_id: u64,
    pub direct_blocks: [u64; DIRECT_BLOCKS],
}

const _: () = assert!(std::mem::size_of::<Inode>() == INODE_SIZE);

impl Inode {
    pub fn new_file(id: u64, time: u64, parent_id: u64) -> Self {
        Self {
            id,
            inode_type: InodeType::File as u8,
            _padding: [0; 7],
            size: 0,
            created_at: time,
            modified_at: time,
            parent_id,
            direct_blocks: [0; DIRECT_BLOCKS],
        }
    }

    pub fn new_directory(id: u64, time: u64, parent_id: u64) -> Self {
        Self {
            id,
            inode_type: InodeType::Directory as u8,
            _padding: [0; 7],
            size: 0,
            created_at: time,
            modified_at: time,
            parent_id,
            direct_blocks: [0; DIRECT_BLOCKS],
        }
    }

    pub fn get_type(&self) -> Result<InodeType, String> {
        match self.inode_type {
            1 => Ok(InodeType::File),
            2 => Ok(InodeType::Directory),
            _ => Err(format!("Invalid inode type: {}", self.inode_type)),
        }
    }

    pub fn is_file(&self) -> bool {
        self.inode_type == InodeType::File as u8
    }

    pub fn is_directory(&self) -> bool {
        self.inode_type == InodeType::Directory as u8
    }
}

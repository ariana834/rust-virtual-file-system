use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use zerocopy::{AsBytes, FromBytes};

use crate::{
    BLOCK_SIZE, DATA_BITMAP_BLOCK, DATA_BLOCKS_START_BLOCK, INODE_BITMAP_BLOCK, INODE_SIZE,
    INODE_TABLE_BLOCKS, INODE_TABLE_START_BLOCK, MAX_INODES, SUPERBLOCK_BLOCK, VFS_MAGIC,
};

use crate::bitmap;
use crate::inode::Inode;
use crate::superblock::Superblock;
use crate::{Error, Result};

pub struct Storage {
    file: RefCell<File>,
    superblock: Superblock,
    inode_bitmap: Vec<u8>,
    data_bitmap: Vec<u8>,
}

fn block_offset(block: u64) -> u64 {
    block * BLOCK_SIZE as u64
}

fn inode_offset(inode_id: u64) -> u64 {
    block_offset(INODE_TABLE_START_BLOCK) + inode_id * INODE_SIZE as u64
}

fn current_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

impl Storage {
    fn read_block(file: &mut File, block: u64) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; BLOCK_SIZE];
        file.seek(SeekFrom::Start(block_offset(block)))
            .map_err(|_| Error::IoSeek)?;
        file.read_exact(&mut buf).map_err(|_| Error::IoRead)?;
        Ok(buf)
    }

    fn write_block(file: &mut File, block: u64, data: &[u8]) -> Result<()> {
        if data.len() != BLOCK_SIZE {
            return Err(Error::Corrupt("block must be exactly BLOCK_SIZE bytes"));
        }
        file.seek(SeekFrom::Start(block_offset(block)))
            .map_err(|_| Error::IoSeek)?;
        file.write_all(data).map_err(|_| Error::IoWrite)?;
        Ok(())
    }

    fn read_superblock(file: &mut File) -> Result<Superblock> {
        let buf = Self::read_block(file, SUPERBLOCK_BLOCK)?;
        Superblock::read_from(&buf).ok_or(Error::Corrupt("invalid superblock"))
    }

    fn write_superblock(file: &mut File, sb: &Superblock) -> Result<()> {
        Self::write_block(file, SUPERBLOCK_BLOCK, sb.as_bytes())
    }

    fn sync_superblock(&mut self) -> Result<()> {
        let mut file = self.file.borrow_mut();
        Self::write_superblock(&mut file, &self.superblock)
    }

    pub fn open(path: &str) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|_| Error::IoOpen)?;

        let is_new = file.metadata().map_err(|_| Error::IoRead)?.len() == 0;

        let mut storage = Self {
            file: RefCell::new(file),
            superblock: Superblock::default(),
            inode_bitmap: vec![0; BLOCK_SIZE],
            data_bitmap: vec![0; BLOCK_SIZE],
        };

        if is_new {
            storage.format_new()?;
        } else {
            let mut f = storage.file.borrow_mut();
            storage.superblock = Self::read_superblock(&mut f)?;
            storage.inode_bitmap = Self::read_block(&mut f, INODE_BITMAP_BLOCK)?;
            storage.data_bitmap = Self::read_block(&mut f, DATA_BITMAP_BLOCK)?;
            if storage.superblock.magic != VFS_MAGIC {
                return Err(Error::Corrupt("not a valid VFS filesystem"));
            }
        }

        Ok(storage)
    }

    fn format_new(&mut self) -> Result<()> {
        self.superblock = Superblock::new();

        {
            let mut file = self.file.borrow_mut();
            Self::write_superblock(&mut file, &self.superblock)?;
        }

        self.inode_bitmap = vec![0u8; BLOCK_SIZE];
        bitmap::set(&mut self.inode_bitmap, 0);
        bitmap::set(&mut self.inode_bitmap, 1);

        {
            let mut file = self.file.borrow_mut();
            Self::write_block(&mut file, INODE_BITMAP_BLOCK, &self.inode_bitmap)?;
        }

        self.data_bitmap = vec![0u8; BLOCK_SIZE];
        bitmap::set(&mut self.data_bitmap, 0);

        {
            let mut file = self.file.borrow_mut();
            Self::write_block(&mut file, DATA_BITMAP_BLOCK, &self.data_bitmap)?;
        }

        let zero = vec![0u8; BLOCK_SIZE];
        {
            let mut file = self.file.borrow_mut();
            for i in 0..INODE_TABLE_BLOCKS {
                Self::write_block(&mut file, INODE_TABLE_START_BLOCK + i, &zero)?;
            }
        }

        let now = current_time();
        let mut root = Inode::new_directory(1, now, 1);

        self.write_inode(&root)?;
        crate::directory::init_directory(self, &mut root, 1, 1)?;
        self.write_inode(&root)?;

        self.file
            .borrow_mut()
            .sync_all()
            .map_err(|_| Error::IoWrite)?;

        Ok(())
    }

    fn write_inode_direct(file: &mut File, inode_id: u64, inode: &Inode) -> Result<()> {
        file.seek(SeekFrom::Start(inode_offset(inode_id)))
            .map_err(|_| Error::IoSeek)?;
        file.write_all(inode.as_bytes())
            .map_err(|_| Error::IoWrite)?;
        Ok(())
    }

    pub fn write_inode(&mut self, inode: &Inode) -> Result<()> {
        let mut file = self.file.borrow_mut();
        Self::write_inode_direct(&mut file, inode.id, inode)
    }

    pub fn read_inode(&self, inode_id: u64) -> Result<Inode> {
        let mut buf = [0u8; INODE_SIZE];
        let mut file = self.file.borrow_mut();
        file.seek(SeekFrom::Start(inode_offset(inode_id)))
            .map_err(|_| Error::IoSeek)?;
        file.read_exact(&mut buf).map_err(|_| Error::IoRead)?;
        Inode::read_from(&buf).ok_or(Error::Corrupt("invalid inode"))
    }

    fn write_data_block_direct(&self, block_id: u64, data: &[u8]) -> Result<()> {
        let mut file = self.file.borrow_mut();
        Self::write_block(&mut file, DATA_BLOCKS_START_BLOCK + block_id, data)
    }

    pub fn read_data_block(&self, block_id: u64) -> Result<Vec<u8>> {
        let mut file = self.file.borrow_mut();
        Self::read_block(&mut file, DATA_BLOCKS_START_BLOCK + block_id)
    }

    pub fn alloc_inode(&mut self) -> Result<u64> {
        let id = bitmap::find_free(&self.inode_bitmap, MAX_INODES).ok_or(Error::NoFreeInodes)?;
        bitmap::set(&mut self.inode_bitmap, id);
        {
            let mut file = self.file.borrow_mut();
            Self::write_block(&mut file, INODE_BITMAP_BLOCK, &self.inode_bitmap)?;
        }
        self.superblock.free_inodes -= 1;
        self.sync_superblock()?;
        Ok(id as u64)
    }

    pub fn alloc_data_block(&mut self) -> Result<u64> {
        let max_blocks = BLOCK_SIZE * 8;
        let id = bitmap::find_free(&self.data_bitmap, max_blocks).ok_or(Error::NoFreeBlocks)?;
        bitmap::set(&mut self.data_bitmap, id);
        {
            let mut file = self.file.borrow_mut();
            Self::write_block(&mut file, DATA_BITMAP_BLOCK, &self.data_bitmap)?;
        }
        self.superblock.free_blocks -= 1;
        self.sync_superblock()?;
        Ok(id as u64)
    }

    pub fn read_inode_data(&self, inode: &Inode, buf: &mut [u8]) -> Result<()> {
        self.read_inode_data_at(inode, 0, buf)
    }

    pub fn read_inode_data_at(&self, inode: &Inode, offset: u64, buf: &mut [u8]) -> Result<()> {
        let mut remaining = buf;
        let mut off = offset as usize;

        while !remaining.is_empty() {
            let block_index = off / BLOCK_SIZE;
            let block_offset = off % BLOCK_SIZE;

            if block_index >= inode.direct_blocks.len() {
                break;
            }

            let block_id = inode.direct_blocks[block_index];

            if block_id == 0 {
                let to_read = remaining.len().min(BLOCK_SIZE - block_offset);
                remaining[..to_read].fill(0);
                remaining = &mut remaining[to_read..];
                off += to_read;
                continue;
            }

            let block = self.read_data_block(block_id)?;

            let to_copy = remaining.len().min(BLOCK_SIZE - block_offset);
            remaining[..to_copy].copy_from_slice(&block[block_offset..block_offset + to_copy]);

            remaining = &mut remaining[to_copy..];
            off += to_copy;
        }

        Ok(())
    }

    // =========================
    // WRITE inode data (SCRIERE)
    // =========================

    pub fn write_inode_data_at(
        &mut self,
        inode: &mut Inode,
        offset: u64,
        data: &[u8],
    ) -> Result<()> {
        let mut remaining = data;
        let mut off = offset as usize;

        while !remaining.is_empty() {
            let block_index = off / BLOCK_SIZE;
            let block_offset = off % BLOCK_SIZE;

            if block_index >= inode.direct_blocks.len() {
                return Err(Error::FileTooLarge);
            }

            if inode.direct_blocks[block_index] == 0 {
                let new_block = self.alloc_data_block()?;
                inode.direct_blocks[block_index] = new_block;

                let zero = vec![0u8; BLOCK_SIZE];
                self.write_data_block_direct(new_block, &zero)?;
            }

            let block_id = inode.direct_blocks[block_index];
            let mut block = self.read_data_block(block_id)?;

            let to_copy = remaining.len().min(BLOCK_SIZE - block_offset);
            block[block_offset..block_offset + to_copy].copy_from_slice(&remaining[..to_copy]);

            self.write_data_block_direct(block_id, &block)?;

            remaining = &remaining[to_copy..];
            off += to_copy;
        }

        inode.modified_at = current_time();
        self.write_inode(inode)?;
        Ok(())
    }

    pub fn append_inode_data(&mut self, inode: &mut Inode, data: &[u8]) -> Result<()> {
        let offset = inode.size;
        self.write_inode_data_at(inode, offset, data)?;
        inode.size += data.len() as u64;
        self.write_inode(inode)?;
        Ok(())
    }
    pub fn free_data_block(&mut self, block_id: u64) -> Result<()> {
        // eliberăm bitul din bitmap
        bitmap::clear(&mut self.data_bitmap, block_id as usize);

        {
            let mut file = self.file.borrow_mut();
            Self::write_block(&mut file, DATA_BITMAP_BLOCK, &self.data_bitmap)?;
        }

        self.superblock.free_blocks += 1;
        self.sync_superblock()?;
        Ok(())
    }
}

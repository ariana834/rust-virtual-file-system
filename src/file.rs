use crate::storage::Storage;
use std::cell::RefCell;
use std::io::{Error, Read, Result as IoResult, Seek, SeekFrom, Write};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct File {
    inode_id: u64,
    offset: u64,
    storage: Rc<RefCell<Storage>>,
}

fn current_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

impl File {
    pub(crate) fn new(inode_id: u64, storage: Rc<RefCell<Storage>>) -> Self {
        Self {
            inode_id,
            offset: 0,
            storage,
        }
    }

    pub fn truncate(&mut self) -> IoResult<()> {
        let mut inode = {
            let storage = self.storage.borrow();
            storage.read_inode(self.inode_id)
        }
        .map_err(Error::other)?;

        for block in inode.direct_blocks.iter_mut() {
            if *block != 0 {
                {
                    let mut storage = self.storage.borrow_mut();
                    storage.free_data_block(*block).map_err(Error::other)?;
                }
                *block = 0;
            }
        }

        inode.size = 0;
        inode.modified_at = current_time();
        self.offset = 0;

        {
            let mut storage = self.storage.borrow_mut();
            storage.write_inode(&inode).map_err(Error::other)?;
        }

        Ok(())
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> IoResult<usize> {
        let inode = {
            let storage = self.storage.borrow();
            storage.read_inode(self.inode_id)
        }
        .map_err(Error::other)?;

        if self.offset >= inode.size {
            return Ok(0);
        }

        let remaining = (inode.size - self.offset) as usize;
        let to_read = remaining.min(buf.len());

        let mut tmp = vec![0u8; to_read];
        {
            let storage = self.storage.borrow();
            storage
                .read_inode_data_at(&inode, self.offset, &mut tmp)
                .map_err(Error::other)?;
        }

        buf[..to_read].copy_from_slice(&tmp);
        self.offset += to_read as u64;

        Ok(to_read)
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> IoResult<usize> {
        let mut inode = {
            let storage = self.storage.borrow();
            storage.read_inode(self.inode_id)
        }
        .map_err(Error::other)?;

        {
            let mut storage = self.storage.borrow_mut();
            storage
                .write_inode_data_at(&mut inode, self.offset, buf)
                .map_err(Error::other)?;
        }

        self.offset += buf.len() as u64;

        if self.offset > inode.size {
            inode.size = self.offset;
            {
                let mut storage = self.storage.borrow_mut();
                storage.write_inode(&inode).map_err(Error::other)?;
            }
        }

        Ok(buf.len())
    }

    fn flush(&mut self) -> IoResult<()> {
        Ok(())
    }
}

impl Seek for File {
    fn seek(&mut self, pos: SeekFrom) -> IoResult<u64> {
        let inode = {
            let storage = self.storage.borrow();
            storage.read_inode(self.inode_id)
        }
        .map_err(Error::other)?;

        let new_offset: i64 = match pos {
            SeekFrom::Start(x) => x as i64,
            SeekFrom::Current(x) => self.offset as i64 + x,
            SeekFrom::End(x) => inode.size as i64 + x,
        };

        if new_offset < 0 {
            return Err(Error::other("invalid seek before start"));
        }

        self.offset = new_offset as u64;
        Ok(self.offset)
    }
}

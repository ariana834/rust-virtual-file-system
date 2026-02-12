use super::Vfs;
use crate::directory::read_dir;
use crate::file::File;
use crate::{Error, Result};

impl Vfs {
    pub fn read_dir(&mut self, path: &str) -> Result<Vec<(String, u64)>> {
        let inode_id = self.resolve_path(path)?;
        let inode = {
            let storage = self.storage.borrow();
            storage.read_inode(inode_id)?
        };

        if !inode.is_directory() {
            return Err(Error::NotADirectory);
        }
        let entries = read_dir(&self.storage.borrow(), &inode)?;
        let mut result = Vec::new();
        for (name, inode_id) in entries {
            if name == "." || name == ".." {
                continue;
            }
            result.push((name, inode_id));
        }
        Ok(result)
    }

    pub fn open(&self, path: &str) -> Result<File> {
        let inode_id = self.resolve_path(path)?;

        let inode = {
            let storage = self.storage.borrow();
            storage.read_inode(inode_id)?
        };

        if !inode.is_file() {
            return Err(Error::NotAFile);
        }

        Ok(File::new(inode_id, self.storage.clone()))
    }
}

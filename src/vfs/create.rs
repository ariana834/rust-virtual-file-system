use super::Vfs;
use crate::directory::{add_entry, init_directory, lookup};
use crate::inode::Inode;
use crate::{Error, Result};

use std::time::{SystemTime, UNIX_EPOCH};

fn current_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

impl Vfs {
    pub fn create_dir(&mut self, path: &str) -> Result<()> {
        let (parent_inode_id, name) = self.resolve_parent(path)?;

        // citim inode-ul părinte
        let mut parent_inode = {
            let storage = self.storage.borrow();
            storage.read_inode(parent_inode_id)?
        };

        if !parent_inode.is_directory() {
            return Err(Error::NotADirectory);
        }

        // verificăm dacă există deja
        {
            let storage = self.storage.borrow();
            if lookup(&storage, &parent_inode, &name)?.is_some() {
                return Err(Error::AlreadyExists);
            }
        }

        // alocăm inode nou
        let inode_id = {
            let mut storage = self.storage.borrow_mut();
            storage.alloc_inode()?
        };

        let now = current_time();
        let mut dir_inode = Inode::new_directory(inode_id, now, parent_inode_id);

        // scriem inode-ul nou
        {
            let mut storage = self.storage.borrow_mut();
            storage.write_inode(&dir_inode)?;
        }

        // inițializăm directorul (. și ..)
        {
            let mut storage = self.storage.borrow_mut();
            init_directory(&mut storage, &mut dir_inode, inode_id, parent_inode_id)?;
            storage.write_inode(&dir_inode)?;
        }

        // adăugăm intrarea în directorul părinte
        {
            let mut storage = self.storage.borrow_mut();
            add_entry(&mut storage, &mut parent_inode, &name, inode_id)?;
            storage.write_inode(&parent_inode)?;
        }

        Ok(())
    }

    pub fn create(&mut self, path: &str) -> Result<()> {
        let (parent_inode_id, name) = self.resolve_parent(path)?;

        // citim inode-ul părinte
        let mut parent_inode = {
            let storage = self.storage.borrow();
            storage.read_inode(parent_inode_id)?
        };

        if !parent_inode.is_directory() {
            return Err(Error::NotADirectory);
        }

        // verificăm dacă există deja
        {
            let storage = self.storage.borrow();
            if lookup(&storage, &parent_inode, &name)?.is_some() {
                return Err(Error::AlreadyExists);
            }
        }

        // alocăm inode nou
        let inode_id = {
            let mut storage = self.storage.borrow_mut();
            storage.alloc_inode()?
        };

        let now = current_time();
        let file_inode = Inode::new_file(inode_id, now, parent_inode_id);

        {
            let mut storage = self.storage.borrow_mut();
            storage.write_inode(&file_inode)?;
        }

        {
            let mut storage = self.storage.borrow_mut();
            add_entry(&mut storage, &mut parent_inode, &name, inode_id)?;
            storage.write_inode(&parent_inode)?;
        }

        Ok(())
    }
}

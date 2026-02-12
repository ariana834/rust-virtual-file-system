use super::Vfs;
use crate::directory::lookup;
use crate::{Error, Result};

impl Vfs {
    pub fn delete(&mut self, path: &str) -> Result<()> {
        if path == "/" {
            return Err(Error::InvalidPath);
        }

        let (parent_inode_id, name) = self.resolve_parent(path)?;

        // citim inode-ul părinte
        let mut parent_inode = {
            let storage = self.storage.borrow();
            storage.read_inode(parent_inode_id)?
        };

        if !parent_inode.is_directory() {
            return Err(Error::NotADirectory);
        }

        // găsim inode-ul țintă
        let target_inode_id = {
            let storage = self.storage.borrow();
            match lookup(&storage, &parent_inode, &name) {
                Ok(Some(id)) => id,
                Ok(None) => return Err(Error::NotFound(name)),
                Err(e) => return Err(e),
            }
        };

        let target_inode = {
            let storage = self.storage.borrow();
            storage.read_inode(target_inode_id)?
        };

        // dacă e director, verificăm dacă e gol
        if target_inode.is_directory() {
            let entries = {
                let storage = self.storage.borrow();
                crate::directory::read_dir(&storage, &target_inode)?
            };

            let has_real_entries = entries.iter().any(|(n, _)| n != "." && n != "..");

            if has_real_entries {
                return Err(Error::DirectoryNotEmpty);
            }
        }

        // ștergem intrarea din directorul părinte
        {
            let mut storage = self.storage.borrow_mut();
            match crate::directory::remove_entry(&mut storage, &mut parent_inode, &name) {
                Ok(_) => {}
                Err(e) => return Err(e),
            }
            match storage.write_inode(&parent_inode) {
                Ok(_) => Ok(()),
                Err(e) => Err(e),
            }
        }
    }
}

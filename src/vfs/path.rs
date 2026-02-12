use super::Vfs;
use crate::{Error, Result};

pub fn split_path(path: &str) -> Result<Vec<&str>> {
    if path.is_empty() {
        return Err(Error::InvalidPath);
    }
    let mut components = Vec::new();
    for comp in path.split('/') {
        if comp.is_empty() {
            continue;
        }
        if comp.contains('\0') {
            return Err(Error::InvalidPath);
        }
        components.push(comp);
    }
    Ok(components)
}
impl Vfs {
    pub fn resolve_path(&self, path: &str) -> Result<u64> {
        let components = split_path(path)?;
        let mut current_inode = if path.starts_with('/') { 1 } else { self.cwd };

        for comp in components {
            if comp == "." {
                continue;
            }

            if comp == ".." {
                let inode = {
                    let storage = self.storage.borrow();
                    storage.read_inode(current_inode)?
                };
                current_inode = inode.parent_id;
                continue;
            }

            let inode = {
                let storage = self.storage.borrow();
                storage.read_inode(current_inode)?
            };

            if !inode.is_directory() {
                return Err(Error::NotADirectory);
            }

            let next_inode = {
                let storage = self.storage.borrow_mut();
                match crate::directory::lookup(&storage, &inode, comp)? {
                    Some(id) => id,
                    None => return Err(Error::NotFound(comp.to_string())),
                }
            };

            current_inode = next_inode;
        }

        Ok(current_inode)
    }

    pub fn resolve_parent(&self, path: &str) -> Result<(u64, String)> {
        let components = split_path(path)?;

        if components.is_empty() {
            return Err(Error::InvalidPath);
        }

        let name = components.last().unwrap().to_string();

        if components.len() == 1 {
            let parent = if path.starts_with('/') { 1 } else { self.cwd };

            return Ok((parent, name));
        }

        //a/b/c
        let parent_path = components[..components.len() - 1].join("/");

        let full_parent_path = if path.starts_with('/') {
            format!("/{}", parent_path)
        } else {
            parent_path
        };

        let parent_inode = self.resolve_path(&full_parent_path)?;
        Ok((parent_inode, name))
    }

    pub fn cd(&mut self, path: &str) -> Result<()> {
        let inode_id = self.resolve_path(path)?;

        let inode = {
            let storage = self.storage.borrow();
            storage.read_inode(inode_id)?
        };

        if !inode.is_directory() {
            return Err(Error::NotADirectory);
        }

        self.cwd = inode_id;
        Ok(())
    }

    pub fn cwd_path(&self) -> Result<String> {
        let mut parts = Vec::new();
        let mut current = self.cwd;

        while current != 1 {
            let inode = {
                let storage = self.storage.borrow();
                storage.read_inode(current)?
            };

            let parent_id = inode.parent_id;
            let parent = {
                let storage = self.storage.borrow();
                storage.read_inode(parent_id)?
            };

            let entries = crate::directory::read_dir(&self.storage.borrow(), &parent)?;

            let mut found = false;
            for (name, inode_id) in entries {
                if inode_id == current {
                    parts.push(name);
                    found = true;
                    break;
                }
            }

            if !found {
                return Err(Error::Corrupt("cannot resolve cwd name"));
            }

            current = parent_id;
        }

        parts.reverse();

        if parts.is_empty() {
            Ok("/".to_string())
        } else {
            Ok(format!("/{}", parts.join("/")))
        }
    }
}

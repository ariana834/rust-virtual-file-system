use super::Vfs;
use crate::Result;

#[derive(Debug, Clone)]
pub struct Metadata {
    pub size: u64,
    pub created_at: u64,
    pub modified_at: u64,
    pub is_file: bool,
    pub is_dir: bool,
}

impl Vfs {
    pub fn metadata(&mut self, path: &str) -> Result<Metadata> {
        let inode_id = self.resolve_path(path)?;

        let inode = {
            let storage = self.storage.borrow();
            storage.read_inode(inode_id)?
        };

        Ok(Metadata {
            size: inode.size,
            created_at: inode.created_at,
            modified_at: inode.modified_at,
            is_file: inode.is_file(),
            is_dir: inode.is_directory(),
        })
    }
}

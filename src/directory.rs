use crate::inode::Inode;
use crate::storage::Storage;
use crate::{Error, Result};
use zerocopy::{AsBytes, FromBytes, FromZeroes, KnownLayout};

const DIR_ENTRY_SIZE: usize = std::mem::size_of::<DirEntry>();

#[repr(C)]
#[derive(Clone, Copy, Debug, AsBytes, FromBytes, FromZeroes, KnownLayout)]
struct DirEntry {
    inode_id: u64,
    name: [u8; 256],
}

impl DirEntry {
    fn new(inode_id: u64, name: &str) -> Self {
        let mut buf = [0u8; 256];
        let bytes = name.as_bytes();
        let len = bytes.len().min(256);
        buf[..len].copy_from_slice(&bytes[..len]);
        Self {
            inode_id,
            name: buf,
        }
    }
    pub fn empty() -> Self {
        Self {
            inode_id: 0,
            name: [0u8; 256],
        }
    }
    pub fn is_free(&self) -> bool {
        self.inode_id == 0
    }
    pub fn name_str(&self) -> Result<&str> {
        let len = self.name.iter().position(|&b| b == 0).unwrap_or(256);
        match std::str::from_utf8(&self.name[..len]) {
            Ok(s) => Ok(s),
            Err(_) => Err(Error::InvalidUtf8),
        }
    }
}

pub fn read_dir(storage: &Storage, inode: &Inode) -> Result<Vec<(String, u64)>> {
    let mut buf = vec![0u8; inode.size as usize];
    storage.read_inode_data(inode, &mut buf)?;

    let mut entries = Vec::new();

    for chunk in buf.chunks_exact(DIR_ENTRY_SIZE) {
        let entry = match DirEntry::read_from(chunk) {
            Some(e) => e,
            None => return Err(Error::Corrupt("invalid dir entry")),
        };
        if entry.is_free() {
            continue;
        }
        let name = entry.name_str()?.to_string();
        entries.push((name, entry.inode_id));
    }
    Ok(entries)
}

pub fn lookup(storage: &Storage, dir_inode: &Inode, name: &str) -> Result<Option<u64>> {
    let entries = read_dir(storage, dir_inode)?;
    for (entry_name, inode_id) in entries {
        if entry_name == name {
            return Ok(Some(inode_id));
        }
    }
    Ok(None)
}

pub fn add_entry(
    storage: &mut Storage,
    dir_inode: &mut Inode,
    name: &str,
    inode_id: u64,
) -> Result<()> {
    let existing = lookup(storage, dir_inode, name)?;
    if existing.is_some() {
        return Err(Error::AlreadyExists);
    }

    let mut buf = vec![0u8; dir_inode.size as usize];
    storage.read_inode_data(dir_inode, &mut buf)?;

    let mut offset = 0u64;

    for chunk in buf.chunks_exact_mut(DIR_ENTRY_SIZE) {
        let entry = match DirEntry::read_from(chunk) {
            Some(e) => e,
            None => return Err(Error::Corrupt("invalid dir entry")),
        };

        if entry.is_free() {
            let new_entry = DirEntry::new(inode_id, name);
            chunk.copy_from_slice(new_entry.as_bytes());
            storage.write_inode_data_at(dir_inode, offset, chunk)?;
            return Ok(());
        }
        offset += DIR_ENTRY_SIZE as u64;
    }

    let new_entry = DirEntry::new(inode_id, name);
    storage.append_inode_data(dir_inode, new_entry.as_bytes())?;
    Ok(())
}

pub fn remove_entry(storage: &mut Storage, dir_inode: &mut Inode, name: &str) -> Result<()> {
    let mut buf = vec![0u8; dir_inode.size as usize];
    storage.read_inode_data(dir_inode, &mut buf)?;

    let mut offset = 0u64;

    for chunk in buf.chunks_exact_mut(DIR_ENTRY_SIZE) {
        let entry = match DirEntry::read_from(chunk) {
            Some(e) => e,
            None => return Err(Error::Corrupt("invalid dir entry")),
        };

        if !entry.is_free() {
            let entry_name = entry.name_str()?;
            if entry_name == name {
                let empty = DirEntry::empty();
                chunk.copy_from_slice(empty.as_bytes());
                storage.write_inode_data_at(dir_inode, offset, chunk)?;
                return Ok(());
            }
        }
        offset += DIR_ENTRY_SIZE as u64;
    }
    Err(Error::NotFound(name.to_string()))
}

pub fn init_directory(
    storage: &mut Storage,
    dir_inode: &mut Inode,
    self_inode: u64,
    parent_inode: u64,
) -> Result<()> {
    let dot = DirEntry::new(self_inode, ".");
    let dotdot = DirEntry::new(parent_inode, "..");

    storage.append_inode_data(dir_inode, dot.as_bytes())?;
    storage.append_inode_data(dir_inode, dotdot.as_bytes())?;
    Ok(())
}

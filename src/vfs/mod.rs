pub mod create;
pub mod delete;
pub mod metadata;
pub mod path;
pub mod read;
use crate::storage::Storage;
use std::cell::RefCell;
use std::rc::Rc;
pub struct Vfs {
    storage: Rc<RefCell<Storage>>,
    cwd: u64,
}
impl Vfs {
    pub fn new(storage: Storage) -> Self {
        Self {
            storage: Rc::new(RefCell::new(storage)),
            cwd: 1,
        }
    }
}

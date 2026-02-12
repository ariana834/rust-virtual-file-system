use std::fmt;

#[derive(Debug)]
pub enum Error {
    InvalidPath,
    NotFound(String),
    AlreadyExists,
    NotADirectory,
    NotAFile,
    DirectoryNotEmpty,

    Corrupt(&'static str),
    InvalidUtf8,

    NoFreeInodes,
    NoFreeBlocks,
    FileTooLarge,

    IoOpen,
    IoRead,
    IoWrite,
    IoSeek,
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidPath => write!(f, "invalid path"),
            Error::NotFound(s) => write!(f, "not found: {}", s),
            Error::AlreadyExists => write!(f, "already exists"),
            Error::NotADirectory => write!(f, "not a directory"),
            Error::NotAFile => write!(f, "not a file"),
            Error::DirectoryNotEmpty => write!(f, "directory not empty"),

            Error::Corrupt(s) => write!(f, "filesystem corrupted: {}", s),
            Error::InvalidUtf8 => write!(f, "invalid utf-8"),

            Error::NoFreeInodes => write!(f, "no free inodes"),
            Error::NoFreeBlocks => write!(f, "no free blocks"),
            Error::FileTooLarge => write!(f, "file too large"),

            Error::IoOpen => write!(f, "failed to open filesystem file"),
            Error::IoRead => write!(f, "disk read error"),
            Error::IoWrite => write!(f, "disk write error"),
            Error::IoSeek => write!(f, "disk seek error"),
        }
    }
}

impl std::error::Error for Error {}

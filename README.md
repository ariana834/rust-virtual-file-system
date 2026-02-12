# Rust Virtual File System

This project implements a block-based virtual file system in Rust, persisted inside a single `.vfs` file.

The system is inspired by traditional Unix-like filesystem design and includes:

- block-level storage management
- inode-based metadata
- bitmap-based allocation
- directory support with fixed-size entries
- high-level VFS operations (create, delete, read, metadata, path resolution)
- interactive CLI interface
- structured test suite

The focus of the project is explicit on-disk layout design, safe low-level serialization, and filesystem logic implemented from first principles.

## Architecture

The filesystem is organized in fixed-size blocks:

- Superblock
- Inode bitmap
- Data block bitmap
- Inode table
- Data blocks

All structures are written directly to disk using explicit memory layout (`#[repr(C)]`) and serialized with `zerocopy`. Compile-time size assertions ensure structural consistency.

Inodes contain:

- file/directory type
- size
- timestamps
- parent reference
- direct block pointers

Directories store fixed-size entries (`inode_id + name[256]`) and support lookup, insertion, removal, and initialization with `.` and `..`.

## Storage and Concurrency Model

The storage layer manages:

- block reads and writes
- inode and data block allocation via bitmaps
- persistent superblock updates

File handles share access to the underlying storage using `Rc<RefCell<Storage>>`, allowing multiple files to be opened and accessed simultaneously in a single-threaded design.

Each file maintains its own offset and supports:

- offset-based reads and writes
- automatic block allocation
- truncate with block deallocation

## VFS Operations

The higher-level VFS layer provides:

- file and directory creation
- deletion
- metadata retrieval
- path resolution
- directory traversal

This layer integrates inode management, directory entries, and block allocation into a consistent filesystem interface.

## CLI Interface

An interactive CLI is provided with support for:

- mkdir
- touch
- ls
- cat
- write (append)
- rm
- stat
- truncate
- cd
- exit

The CLI operates directly on the persistent `.vfs` file.

## Testing

The project includes tests covering:

- allocation logic
- file creation and deletion
- metadata handling
- path resolution
- read/write correctness
- large file persistence

//! The page-aligned backing file. **Yours to implement** (Phase 3, used by the `userfaultfd` backend).
//!
//! One file, one fixed slot per slab at a page-aligned offset. Reads and writes
//! are positional (`pread`/`pwrite`, `FileExt::read_exact_at`/`write_all_at`),
//! never seek-then-read, so concurrent fetches need no lock.
//!
//! Acceptance tests: `tests/store.rs`.

// TODO(you): delete once every stub here is implemented.
#![allow(unused_variables, dead_code)]

use std::io;
use std::path::Path;

use crate::SlabId;

/// The alignment every slot offset and transfer length must respect.
pub const ALIGN: usize = 4096;

pub struct BackingStore {
    // TODO(you): the file, the slot size.
}

impl BackingStore {
    /// Create (or truncate) a store for `slabs` slots of `slab_bytes` each.
    ///
    /// Contract: `slab_bytes` must be a multiple of [`ALIGN`] (else
    /// `InvalidInput`); the file is sized up front, so a write never grows it.
    pub fn create(path: &Path, slabs: usize, slab_bytes: usize) -> io::Result<Self> {
        todo!("store::BackingStore::create")
    }

    /// Byte offset of a slab's slot.
    pub fn offset(&self, slab: SlabId) -> u64 {
        todo!("store::BackingStore::offset")
    }

    /// Write a slab's bytes to its slot. `data.len()` equals the slot size.
    pub fn write(&self, slab: SlabId, data: &[u8]) -> io::Result<()> {
        todo!("store::BackingStore::write")
    }

    /// Read a slab's slot into `buf`. `buf.len()` equals the slot size.
    ///
    /// Hint: for `O_DIRECT` (Linux) the buffer address must be aligned too. What
    /// does a `Vec<u8>` promise about alignment, and what do you use instead?
    pub fn read(&self, slab: SlabId, buf: &mut [u8]) -> io::Result<()> {
        todo!("store::BackingStore::read")
    }
}

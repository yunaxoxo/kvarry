//! The Linux `userfaultfd` backend. **Yours to implement** (Phase 6).
//!
//! Compiled only on Linux with `--features uffd`. It implements the same
//! [`FaultBackend`] the simulator does, with real memory: an arena reserved
//! with `mmap(MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE)`, registered with
//! `UFFDIO_REGISTER_MODE_MISSING`, a fault-handling thread reading
//! `uffd_msg` events, `UFFDIO_COPY` to map fetched slabs in, `UFFDIO_ZEROPAGE`
//! for never-written ones, and `madvise(MADV_DONTNEED)` to evict.
//!
//! Requires `vm.unprivileged_userfaultfd = 1` or `CAP_SYS_PTRACE`, or the
//! `UFFD_USER_MODE_ONLY` flag (Linux 5.11+).
//!
//! Acceptance tests: `tests/uffd.rs` (Linux CI only).

// TODO(you): delete once every stub here is implemented.
#![allow(unused_variables, dead_code)]

use std::path::Path;

use crate::backend::{FaultBackend, Result};
use crate::{Geometry, SlabId};

pub struct UffdBackend {
    geometry: Geometry,
    // TODO(you): the arena, the userfaultfd, the handler thread, the store.
}

impl UffdBackend {
    /// Reserve the arena, open and register the userfaultfd, start the handler, create the store.
    pub fn new(geometry: Geometry, store_path: &Path) -> std::io::Result<Self> {
        todo!("uffd::UffdBackend::new")
    }
}

impl FaultBackend for UffdBackend {
    fn geometry(&self) -> &Geometry {
        &self.geometry
    }
    fn now_ns(&self) -> u64 {
        todo!("uffd::now_ns")
    }
    fn advance(&mut self, ns: u64) {
        todo!("uffd::advance")
    }
    fn is_resident(&self, slab: SlabId) -> bool {
        todo!("uffd::is_resident")
    }
    fn is_fetching(&self, slab: SlabId) -> bool {
        todo!("uffd::is_fetching")
    }
    fn is_stored(&self, slab: SlabId) -> bool {
        todo!("uffd::is_stored")
    }
    fn resident_slabs(&self) -> Vec<SlabId> {
        todo!("uffd::resident_slabs")
    }
    fn fetching_slabs(&self) -> Vec<SlabId> {
        todo!("uffd::fetching_slabs")
    }
    fn resident_bytes(&self) -> usize {
        todo!("uffd::resident_bytes")
    }
    fn zero_fill(&mut self, slab: SlabId) -> Result<()> {
        todo!("uffd::zero_fill")
    }
    fn start_fetch(&mut self, slab: SlabId) -> Result<u64> {
        todo!("uffd::start_fetch")
    }
    fn wait_for(&mut self, slab: SlabId) -> Result<u64> {
        todo!("uffd::wait_for")
    }
    fn evict(&mut self, slab: SlabId) -> Result<()> {
        todo!("uffd::evict")
    }
    fn read(&mut self, slab: SlabId) -> Result<()> {
        todo!("uffd::read")
    }
    fn write(&mut self, slab: SlabId, token: usize) -> Result<()> {
        todo!("uffd::write")
    }
}

/// What resolving one missing-page fault costs on this machine (Phase 0 gate).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultCost {
    pub median_ns: u64,
    pub p99_ns: u64,
}

/// Phase 0, before anything else on Linux: touch `samples` missing slabs of
/// `slab_bytes` in a registered arena and time touch-to-resume, with the
/// handler resolving each by `UFFDIO_COPY` from memory (no disk), so the number
/// is the mechanism's own overhead.
///
/// Hint: time on the faulting thread, from just before the touch to just after
/// it returns. Which clock (`CLOCK_MONOTONIC_RAW`?) and why discard warm-up?
pub fn fault_cost_probe(slab_bytes: usize, samples: usize) -> std::io::Result<FaultCost> {
    todo!("uffd::fault_cost_probe")
}

//! The machine a pager runs on. **Finished**: the trait is the contract.
//!
//! A backend owns physical residency (which slabs have RAM behind them), the
//! backing store (where evicted slabs live), and time. The simulator
//! (`sim.rs`) implements it deterministically on any OS; `uffd.rs` implements
//! it with real page faults on Linux. The pager never knows which it has.

use crate::{Geometry, SlabId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendError {
    /// The slab has no RAM behind it: touching it would fault.
    NotResident(SlabId),
    /// The slab already has RAM: mapping it again would fail (`EEXIST` for `UFFDIO_COPY`).
    AlreadyResident(SlabId),
    /// The slab was never written, so there is nothing to fetch; zero-fill it instead.
    NeverStored(SlabId),
    /// A fetch for the slab is already in flight.
    AlreadyFetching(SlabId),
    /// No fetch for the slab is in flight.
    NotFetching(SlabId),
    /// An operating-system error.
    Io(String),
}

impl std::fmt::Display for BackendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for BackendError {}

pub type Result<T> = std::result::Result<T, BackendError>;

pub trait FaultBackend {
    fn geometry(&self) -> &Geometry;

    /// Nanoseconds on this backend's clock (virtual in the simulator).
    fn now_ns(&self) -> u64;

    /// Let `ns` of compute time pass. Completed fetches are mapped in as time passes.
    fn advance(&mut self, ns: u64);

    fn is_resident(&self, slab: SlabId) -> bool;

    fn is_fetching(&self, slab: SlabId) -> bool;

    /// True if the slab has ever been written back to the store.
    fn is_stored(&self, slab: SlabId) -> bool;

    /// Slabs with RAM behind them, ascending.
    fn resident_slabs(&self) -> Vec<SlabId>;

    /// Slabs with a fetch in flight, ascending.
    fn fetching_slabs(&self) -> Vec<SlabId>;

    /// Bytes of RAM currently backing slabs (resident slabs, plus fetches in flight,
    /// whose staging buffers are already allocated).
    fn resident_bytes(&self) -> usize;

    /// Make a never-stored slab resident and zero (`UFFDIO_ZEROPAGE`).
    fn zero_fill(&mut self, slab: SlabId) -> Result<()>;

    /// Start reading a stored slab back; returns when it will be resident.
    /// The slab becomes resident by itself once the clock reaches that time.
    fn start_fetch(&mut self, slab: SlabId) -> Result<u64>;

    /// Block until an in-flight fetch completes. Returns the nanoseconds waited.
    fn wait_for(&mut self, slab: SlabId) -> Result<u64>;

    /// Write a resident slab back to the store and release its RAM (`MADV_DONTNEED`).
    fn evict(&mut self, slab: SlabId) -> Result<()>;

    /// Compute reads a resident slab.
    fn read(&mut self, slab: SlabId) -> Result<()>;

    /// Compute writes `token`'s K and V into a resident slab.
    fn write(&mut self, slab: SlabId, token: usize) -> Result<()>;
}

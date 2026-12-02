//! Slab states, pinning and victim choice. **Yours to implement.**
//!
//! The page table is the pager's memory of what it has done: which slabs it
//! has zero-filled, fetched, or evicted; which are pinned; how recently each
//! was used. The backend is the truth about RAM; after every step the two
//! must agree.
//!
//! Acceptance tests: `tests/page_table.rs` (each test is `#[ignore]` until you
//! start the step; delete the attribute when you do).

// TODO(you): delete once every stub here is implemented.
#![allow(unused_variables, dead_code)]

use serde::Serialize;

use crate::{AttentionShape, Geometry, SlabId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SlabState {
    /// Never touched: no RAM, nothing stored. First touch zero-fills.
    Unmapped,
    /// RAM behind it.
    Resident,
    /// A fetch from the store is in flight.
    Fetching,
    /// Evicted: the store holds it, RAM does not.
    Stored,
}

pub struct PageTable {
    // TODO(you): states, recency, pins, budget.
}

impl PageTable {
    /// Every slab starts `Unmapped`; nothing is pinned until [`PageTable::set_position`].
    pub fn new(geometry: &Geometry, attention: AttentionShape, budget_bytes: usize) -> Self {
        todo!("page_table::PageTable::new")
    }

    pub fn state(&self, slab: SlabId) -> SlabState {
        todo!("page_table::PageTable::state")
    }

    /// Record a transition the pager just caused or observed.
    ///
    /// Contract: only these transitions are legal, anything else panics with
    /// the slab and both states in the message: `Unmapped → Resident`
    /// (zero-fill), `Resident → Stored` (evict), `Stored → Fetching` (start a
    /// fetch), `Fetching → Resident` (fetch complete).
    pub fn set_state(&mut self, slab: SlabId, state: SlabState) {
        todo!("page_table::PageTable::set_state")
    }

    /// Record that compute used `slab` at `now_ns`.
    pub fn touch(&mut self, slab: SlabId, now_ns: u64) {
        todo!("page_table::PageTable::touch")
    }

    /// Compute is about to run `layer` for token `t`: the pinned set moves with it.
    ///
    /// Pinned: the slabs holding the attention sinks, in every layer (they are
    /// small and every step reads them), and the slabs holding token `t`'s window
    /// in `layer` only (see [`AttentionShape::ranges`]). Other layers' windows
    /// are not pinned: when the budget is smaller than every layer's window,
    /// layers must stream through RAM, and that is what prefetching is for.
    pub fn set_position(&mut self, t: usize, layer: usize) {
        todo!("page_table::PageTable::set_position")
    }

    pub fn is_pinned(&self, slab: SlabId) -> bool {
        todo!("page_table::PageTable::is_pinned")
    }

    /// Every pinned slab, ascending (for the trace).
    pub fn pinned(&self) -> Vec<SlabId> {
        todo!("page_table::PageTable::pinned")
    }

    /// Slabs to evict so that `need_bytes` more can be made resident, coldest first.
    ///
    /// Contract: only `Resident`, unpinned slabs; enough of them to free
    /// `need_bytes` if that many exist, else all of them; deterministic (ties
    /// broken by slab id). Pure: choosing does not evict.
    ///
    /// Hints: LRU is the baseline. Which slabs does LRU evict at the worst
    /// moment in a layer-by-layer workload, and what would CLOCK or a
    /// layer-distance rule do differently? Measure before you choose.
    pub fn victims(&self, need_bytes: usize) -> Vec<SlabId> {
        todo!("page_table::PageTable::victims")
    }
}

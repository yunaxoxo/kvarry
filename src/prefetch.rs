//! The layer-ahead prefetcher. **Yours to implement.**
//!
//! While layer `l` computes token `t`, layers `l+1 .. l+depth` will soon read
//! their own sink and window slabs for the same token. Fetching those now hides
//! the NVMe round trip behind compute.
//!
//! Acceptance tests: `tests/prefetch.rs`.

// TODO(you): delete once the stub is implemented.
#![allow(unused_variables, dead_code)]

use crate::SlabId;
use crate::workload::{Step, Workload};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerAhead {
    /// How many layers ahead to fetch. 0 disables prefetching (reactive paging).
    pub depth: usize,
}

impl LayerAhead {
    /// The slabs worth fetching while `step` computes, nearest layer first.
    ///
    /// Contract: the slabs the next `depth` steps of the workload will read,
    /// in the order they will be read, without duplicates, excluding slabs
    /// `step` itself reads. Past the last layer, the next token's first layers
    /// follow. Empty for `depth == 0`.
    ///
    /// Hint: the workload can tell you what a future step reads. In the
    /// `userfaultfd` backend there is no workload object, only fault addresses:
    /// how would you infer the same plan from the stride of recent faults?
    pub fn plan(&self, workload: &Workload, step: &Step) -> Vec<SlabId> {
        todo!("prefetch::LayerAhead::plan")
    }
}

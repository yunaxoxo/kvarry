//! # sluice: a userspace demand pager for transformer KV caches
//!
//! | File            | Status                                                          |
//! |-----------------|-----------------------------------------------------------------|
//! | `lib.rs`        | **done**: geometry, attention shape, shared types               |
//! | `backend.rs`    | **done**: the [`FaultBackend`] trait every pager runs on        |
//! | `sim.rs`        | **done**: a deterministic machine (virtual clock, modelled NVMe)|
//! | `workload.rs`   | **done**: transformer-shaped access traces                      |
//! | `report.rs`     | **done**: outcomes, percentiles, the JSON trace                 |
//! | `page_table.rs` | **`todo!()`**: slab states, pinning, victim choice              |
//! | `prefetch.rs`   | **`todo!()`**: the layer-ahead prefetcher                       |
//! | `governor.rs`   | **`todo!()`**: thrash breaker, swap-or-recompute (cost table done) |
//! | `pager.rs`      | **`todo!()`**: one access, end to end (the run loop is done)    |
//! | `store.rs`      | **`todo!()`**: the page-aligned backing file (uffd backend)     |
//! | `uffd.rs`       | **`todo!()`**: the Linux `userfaultfd` backend (`--features uffd`) |
//!
//! The pager is written once against [`FaultBackend`]. The simulator runs it
//! deterministically on any OS; the `userfaultfd` backend runs the same pager
//! against real page faults on Linux.

pub mod backend;
pub mod governor;
pub mod page_table;
pub mod pager;
pub mod prefetch;
pub mod report;
pub mod sim;
pub mod store;
pub mod workload;

#[cfg(all(target_os = "linux", feature = "uffd"))]
pub mod uffd;

use serde::{Deserialize, Serialize};

/// Index of one slab in the arena (layer-major: all of layer 0's slabs, then layer 1's, ...).
pub type SlabId = usize;

/// The shape of the KV arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Geometry {
    /// Transformer layers.
    pub layers: usize,
    /// Context capacity in tokens.
    pub tokens: usize,
    /// Tokens stored per slab, per layer.
    pub tokens_per_slab: usize,
    /// Bytes of K and V for one token in one layer.
    pub bytes_per_token_layer: usize,
}

impl Geometry {
    pub fn new(
        layers: usize,
        tokens: usize,
        tokens_per_slab: usize,
        bytes_per_token_layer: usize,
    ) -> Result<Self, String> {
        if layers == 0 || tokens == 0 || tokens_per_slab == 0 || bytes_per_token_layer == 0 {
            return Err("every geometry field must be greater than 0".into());
        }
        Ok(Self {
            layers,
            tokens,
            tokens_per_slab,
            bytes_per_token_layer,
        })
    }

    pub fn slabs_per_layer(&self) -> usize {
        self.tokens.div_ceil(self.tokens_per_slab)
    }

    pub fn slab_count(&self) -> usize {
        self.layers * self.slabs_per_layer()
    }

    pub fn slab_bytes(&self) -> usize {
        self.tokens_per_slab * self.bytes_per_token_layer
    }

    /// The slab holding `token` of `layer`.
    pub fn slab_of(&self, layer: usize, token: usize) -> SlabId {
        debug_assert!(layer < self.layers && token < self.tokens);
        layer * self.slabs_per_layer() + token / self.tokens_per_slab
    }

    pub fn layer_of(&self, slab: SlabId) -> usize {
        slab / self.slabs_per_layer()
    }

    /// The first token a slab holds.
    pub fn first_token(&self, slab: SlabId) -> usize {
        (slab % self.slabs_per_layer()) * self.tokens_per_slab
    }
}

/// Which past tokens each decode step reads: StreamingLLM-style attention
/// over the first `sink_tokens` (attention sinks) plus the last `window`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttentionShape {
    pub sink_tokens: usize,
    pub window: usize,
}

impl AttentionShape {
    /// The token ranges token `t` attends to: `[0, sink)` and `[max(sink, t+1-window), t]`.
    pub fn ranges(&self, t: usize) -> [std::ops::Range<usize>; 2] {
        let sink_end = self.sink_tokens.min(t + 1);
        let window_start = (t + 1).saturating_sub(self.window).max(sink_end);
        [0..sink_end, window_start..t + 1]
    }
}

//! Thrash breaker and swap-or-recompute. **The governor is yours; the cost table is finished.**
//!
//! Acceptance tests: `tests/governor.rs`.

// TODO(you): delete once every stub here is implemented.
#![allow(unused_variables, dead_code)]

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Measured or assumed costs, read from a JSON file (`costs/default.json`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CostTable {
    pub nvme_rtt_us: f64,
    pub nvme_gb_per_s: f64,
    /// Time to recompute one token's K and V for one layer.
    pub recompute_us_per_token_layer: f64,
    /// Recompute only when swapping costs more than `kappa` times recomputing.
    pub kappa: f64,
}

impl CostTable {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let table: Self =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let positive = [
            table.nvme_rtt_us,
            table.nvme_gb_per_s,
            table.recompute_us_per_token_layer,
            table.kappa,
        ];
        if positive.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err(format!(
                "{}: every cost must be a positive number",
                path.display()
            ));
        }
        Ok(table)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Swap,
    Recompute,
}

pub struct Governor {
    // TODO(you): the cost table, a window of recent stalls, a bandwidth estimate.
}

impl Governor {
    pub fn new(costs: CostTable, max_depth: usize) -> Self {
        todo!("governor::Governor::new")
    }

    /// Predicted time to page `bytes` in: round trip plus bytes over bandwidth,
    /// using the *measured* bandwidth once fetches have been observed.
    pub fn t_swap_ns(&self, bytes: usize) -> u64 {
        todo!("governor::Governor::t_swap_ns")
    }

    /// Predicted time to recompute `tokens` tokens of one layer.
    pub fn t_recompute_ns(&self, tokens: usize) -> u64 {
        todo!("governor::Governor::t_recompute_ns")
    }

    /// Swap unless swapping costs more than `kappa` times recomputing.
    pub fn decide(&self, bytes: usize, tokens: usize) -> Decision {
        todo!("governor::Governor::decide")
    }

    /// A fetch of `bytes` took `ns` from start to resident: update the bandwidth estimate.
    pub fn record_fetch(&mut self, bytes: usize, ns: u64) {
        todo!("governor::Governor::record_fetch")
    }

    /// A step stalled for `stall_ns` in total.
    pub fn record_stall(&mut self, stall_ns: u64) {
        todo!("governor::Governor::record_stall")
    }

    /// The prefetch depth to use now: `max_depth` normally, lower while the
    /// device is saturated (prefetches themselves are what is queueing), never
    /// stuck at 0.
    ///
    /// Hint: when prefetching makes stalls *worse*, what is the signal that
    /// distinguishes it from a workload that simply needs more prefetching?
    pub fn depth(&self) -> usize {
        todo!("governor::Governor::depth")
    }
}

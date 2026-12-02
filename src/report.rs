//! Outcomes, statistics and the JSON trace the cockpit reads. **Finished.**

use serde::Serialize;

use crate::SlabId;
use crate::workload::Workload;

/// What happened to one slab access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    /// Resident when compute touched it.
    Hit,
    /// A prefetch was in flight; compute waited for the rest of it.
    PrefetchJoin { waited_ns: u64 },
    /// Not resident and not fetching: a synchronous fault.
    Fault { waited_ns: u64 },
    /// First touch of a never-written slab: zero-filled, no I/O.
    ZeroFill,
    /// The governor chose to recompute instead of fetching.
    Recompute { cost_ns: u64 },
}

impl Access {
    pub fn stall_ns(&self) -> u64 {
        match *self {
            Access::PrefetchJoin { waited_ns } | Access::Fault { waited_ns } => waited_ns,
            Access::Recompute { cost_ns } => cost_ns,
            Access::Hit | Access::ZeroFill => 0,
        }
    }
}

/// Everything one step did, for the trace.
#[derive(Debug, Clone, Serialize)]
pub struct StepRecord {
    pub token: usize,
    pub layer: usize,
    pub prefill: bool,
    pub at_ns: u64,
    pub accesses: Vec<(SlabId, Access)>,
    pub evicted: Vec<SlabId>,
    pub prefetched: Vec<SlabId>,
    pub resident: Vec<SlabId>,
    pub fetching: Vec<SlabId>,
    pub pinned: Vec<SlabId>,
    pub resident_bytes: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Summary {
    pub steps: usize,
    pub accesses: usize,
    pub hits: usize,
    pub prefetch_joins: usize,
    pub faults: usize,
    pub zero_fills: usize,
    pub recomputes: usize,
    pub evictions: usize,
    pub prefetches: usize,
    pub stall_ns_total: u64,
    pub stall_ns_p50: u64,
    pub stall_ns_p99: u64,
    pub peak_resident_bytes: usize,
    pub budget_bytes: usize,
    pub elapsed_ns: u64,
}

/// Nearest-rank percentile of `values` (sorted ascending), `p` in (0, 100]. 0 for empty input.
pub fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

pub fn summarize(records: &[StepRecord], budget_bytes: usize, elapsed_ns: u64) -> Summary {
    let mut s = Summary {
        steps: records.len(),
        budget_bytes,
        elapsed_ns,
        ..Summary::default()
    };
    // Stall per step: what one layer of compute waited for in total.
    let mut stalls: Vec<u64> = Vec::with_capacity(records.len());
    for r in records {
        let mut step_stall = 0;
        for (_, a) in &r.accesses {
            s.accesses += 1;
            step_stall += a.stall_ns();
            match a {
                Access::Hit => s.hits += 1,
                Access::PrefetchJoin { .. } => s.prefetch_joins += 1,
                Access::Fault { .. } => s.faults += 1,
                Access::ZeroFill => s.zero_fills += 1,
                Access::Recompute { .. } => s.recomputes += 1,
            }
        }
        s.evictions += r.evicted.len();
        s.prefetches += r.prefetched.len();
        s.peak_resident_bytes = s.peak_resident_bytes.max(r.resident_bytes);
        s.stall_ns_total += step_stall;
        stalls.push(step_stall);
    }
    stalls.sort_unstable();
    s.stall_ns_p50 = percentile(&stalls, 50.0);
    s.stall_ns_p99 = percentile(&stalls, 99.0);
    s
}

/// One configuration's run, as the cockpit reads it.
#[derive(Debug, Clone, Serialize)]
pub struct Run {
    pub name: String,
    pub prefetch_depth: usize,
    pub summary: Summary,
    pub steps: Vec<StepRecord>,
}

/// The file `kvarry run --out` and `kvarry compare --out` write.
#[derive(Debug, Clone, Serialize)]
pub struct Trace {
    pub source: &'static str,
    pub workload: Workload,
    pub slab_bytes: usize,
    pub runs: Vec<Run>,
}

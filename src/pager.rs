//! One access, end to end. **`Pager::step` is yours; construction and the run loop are finished.**
//!
//! Acceptance tests: `tests/pager.rs`.

use crate::backend::FaultBackend;
use crate::governor::{CostTable, Governor};
use crate::page_table::PageTable;
use crate::prefetch::LayerAhead;
use crate::report::{StepRecord, Summary, summarize};
use crate::workload::{Step, Workload};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// RAM the pager may use for slabs (resident plus fetches in flight).
    pub budget_bytes: usize,
    /// Layers to prefetch ahead; 0 is reactive paging.
    pub prefetch_depth: usize,
    /// Let the governor choose recomputation over a fetch.
    pub allow_recompute: bool,
    /// Compute time of one layer for one token.
    pub compute_ns_per_step: u64,
}

pub struct Pager<B: FaultBackend> {
    pub backend: B,
    pub table: PageTable,
    pub prefetch: LayerAhead,
    pub governor: Governor,
    pub workload: Workload,
    pub config: Config,
}

impl<B: FaultBackend> Pager<B> {
    pub fn new(backend: B, workload: Workload, config: Config, costs: CostTable) -> Self {
        let table = PageTable::new(&workload.geometry, workload.attention, config.budget_bytes);
        Self {
            backend,
            table,
            prefetch: LayerAhead {
                depth: config.prefetch_depth,
            },
            governor: Governor::new(costs, config.prefetch_depth),
            workload,
            config,
        }
    }

    /// Serve one step: make every slab it reads or writes resident, read and
    /// write them through the backend, stay within budget, and launch prefetches.
    ///
    /// Contract (the record's `accesses`, `evicted` and `prefetched`; the run
    /// loop fills the rest):
    ///
    /// * one `accesses` entry per slab in `step.reads`, then one per distinct slab
    ///   in `step.writes`, in order, each classified as in [`crate::report::Access`];
    /// * `backend.read` for every read and `backend.write` for every write succeed;
    /// * `backend.resident_bytes()` never exceeds `config.budget_bytes` at any
    ///   moment, and no pinned slab is ever evicted;
    /// * every slab the step reads or writes is still resident when the step ends;
    /// * the page table agrees with the backend afterwards;
    /// * a recomputed slab counts its cost as stall time and is then resident.
    ///
    /// Hint: settle the order on paper. Update pins, reconcile fetches that
    /// completed while the previous step computed, serve reads, serve writes,
    /// then prefetch with whatever budget is left. Which of those may evict,
    /// and what may each of them evict?
    // TODO(you): delete this attribute once `step` is implemented.
    #[allow(unused_variables)]
    pub fn step(&mut self, step: &Step) -> StepRecord {
        todo!("pager::Pager::step")
    }

    /// Run the whole workload. Finished.
    pub fn run(mut self) -> (Vec<StepRecord>, Summary, B) {
        let steps: Vec<Step> = self.workload.steps().collect();
        let mut records = Vec::with_capacity(steps.len());
        for step in &steps {
            let mut record = self.step(step);
            record.at_ns = self.backend.now_ns();
            record.resident = self.backend.resident_slabs();
            record.fetching = self.backend.fetching_slabs();
            record.pinned = self.table.pinned();
            record.resident_bytes = self.backend.resident_bytes();
            records.push(record);
            self.backend.advance(self.config.compute_ns_per_step);
        }
        let summary = summarize(&records, self.config.budget_bytes, self.backend.now_ns());
        (records, summary, self.backend)
    }
}

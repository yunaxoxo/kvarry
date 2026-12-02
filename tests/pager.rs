//! The pager end to end on the simulator (src/pager.rs and everything it uses).

use sluice::backend::FaultBackend;
use sluice::governor::CostTable;
use sluice::pager::{Config, Pager};
use sluice::report::Access;
use sluice::sim::{IoModel, SimBackend};
use sluice::workload::Workload;
use sluice::{AttentionShape, Geometry};

const COSTS: CostTable = CostTable {
    nvme_rtt_us: 80.0,
    nvme_gb_per_s: 3.0,
    recompute_us_per_token_layer: 2.5,
    kappa: 1.25,
};

/// 8 layers; each decode step reads one sink slab and 9 window slabs per layer. A budget of 40
/// slabs holds the 8 sink slabs, the current layer's window and about two layers ahead, not all 80.
fn workload() -> Workload {
    let g = Geometry::new(8, 1024, 16, 4096).unwrap();
    Workload::new(
        g,
        AttentionShape {
            sink_tokens: 4,
            window: 128,
        },
        256,
        64,
    )
    .unwrap()
}

fn run(
    depth: usize,
    budget_slabs: usize,
) -> (
    sluice::report::Summary,
    Vec<sluice::report::StepRecord>,
    SimBackend,
) {
    let w = workload();
    let budget = budget_slabs * w.geometry.slab_bytes();
    let config = Config {
        budget_bytes: budget,
        prefetch_depth: depth,
        allow_recompute: false,
        compute_ns_per_step: 300_000,
    };
    let backend = SimBackend::new(w.geometry.clone(), IoModel::default());
    let (records, summary, backend) = Pager::new(backend, w, config, COSTS).run();
    (summary, records, backend)
}

#[test]
#[ignore = "stub: pager::Pager::step"]
fn content_survives_and_the_budget_holds_at_every_instant() {
    let (summary, _, backend) = run(2, 40);
    backend.verify().unwrap();
    assert!(backend.peak_resident_bytes() <= summary.budget_bytes);
}

#[test]
#[ignore = "stub: pager::Pager::step"]
fn a_slab_pinned_and_resident_never_faults_next_step() {
    let (_, records, _) = run(2, 40);
    for pair in records.windows(2) {
        let (before, now) = (&pair[0], &pair[1]);
        for (slab, access) in &now.accesses {
            let kept = before.pinned.contains(slab)
                && before.resident.contains(slab)
                && now.pinned.contains(slab);
            if kept {
                assert!(
                    !matches!(access, Access::Fault { .. }),
                    "pinned slab {slab} faulted at token {}",
                    now.token
                );
            }
        }
    }
}

#[test]
#[ignore = "stub: pager::Pager::step"]
fn every_step_ends_with_its_slabs_resident() {
    let (_, records, _) = run(1, 40);
    for r in &records {
        for (slab, _) in &r.accesses {
            assert!(
                r.resident.contains(slab),
                "slab {slab} not resident after its step"
            );
        }
    }
}

#[test]
#[ignore = "stub: pager::Pager::step"]
fn layer_ahead_cuts_stall_by_three_quarters() {
    let (reactive, _, _) = run(0, 40);
    let (ahead, _, _) = run(2, 40);
    assert!(reactive.faults > 0);
    assert!(
        ahead.stall_ns_total * 4 <= reactive.stall_ns_total,
        "{} vs {}",
        ahead.stall_ns_total,
        reactive.stall_ns_total
    );
}

#[test]
#[ignore = "stub: pager::Pager::step"]
fn a_budget_that_fits_everything_never_evicts() {
    let w = workload();
    let (summary, _, backend) = run(2, w.geometry.slab_count());
    assert_eq!((summary.evictions, summary.faults), (0, 0));
    assert_eq!(backend.resident_bytes(), summary.peak_resident_bytes);
}

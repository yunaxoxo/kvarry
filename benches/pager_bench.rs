//! Reactive paging against layer-ahead prefetch, on the simulator, at three RAM budgets.
//!
//! Prints one row per run: simulated stall (exact, deterministic) and the pager's own wall time
//! (how fast your code is). Run with `cargo bench --bench pager_bench`.

use std::time::Instant;

use sluice::governor::CostTable;
use sluice::pager::{Config, Pager};
use sluice::sim::{IoModel, SimBackend};
use sluice::workload::Workload;
use sluice::{AttentionShape, Geometry};

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let costs = match CostTable::load(std::path::Path::new("costs/default.json")) {
        Ok(c) => c,
        Err(e) => return eprintln!("pager_bench: {e}"),
    };
    let geometry = Geometry::new(8, 1024, 16, 4096).expect("valid geometry");
    let attention = AttentionShape {
        sink_tokens: 4,
        window: 128,
    };
    let workload = Workload::new(geometry, attention, 256, 128).expect("fits the arena");

    println!(
        "{:>8} {:>6} {:>8} {:>8} {:>12} {:>12} {:>10}",
        "budget", "depth", "faults", "joins", "stall ms", "p99 µs", "wall ms"
    );
    for budget_slabs in [30, 40, 60] {
        for depth in [0, 1, 2] {
            let config = Config {
                budget_bytes: budget_slabs * workload.geometry.slab_bytes(),
                prefetch_depth: depth,
                allow_recompute: false,
                compute_ns_per_step: 300_000,
            };
            let w = workload.clone();
            let started = Instant::now();
            let outcome = std::panic::catch_unwind(move || {
                let backend = SimBackend::new(w.geometry.clone(), IoModel::default());
                Pager::new(backend, w, config, costs).run().1
            });
            let wall = started.elapsed();
            match outcome {
                Ok(s) => println!(
                    "{:>8} {:>6} {:>8} {:>8} {:>12.2} {:>12.1} {:>10.2}",
                    budget_slabs,
                    depth,
                    s.faults,
                    s.prefetch_joins,
                    s.stall_ns_total as f64 / 1e6,
                    s.stall_ns_p99 as f64 / 1e3,
                    wall.as_secs_f64() * 1e3
                ),
                Err(panic) => {
                    let msg = panic
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                        .unwrap_or_default();
                    return eprintln!(
                        "pager_bench: not built yet: {}",
                        msg.trim_start_matches("not yet implemented: ")
                    );
                }
            }
        }
    }
}

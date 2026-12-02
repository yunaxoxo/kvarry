//! Governor (src/governor.rs).

use kvarry::governor::{CostTable, Decision, Governor};

const COSTS: CostTable = CostTable {
    nvme_rtt_us: 80.0,
    nvme_gb_per_s: 2.0,
    recompute_us_per_token_layer: 2.0,
    kappa: 1.25,
};

#[test]
fn the_default_cost_table_loads() {
    let t = CostTable::load(std::path::Path::new("costs/default.json")).unwrap();
    assert!(t.kappa > 1.0);
}

#[test]
#[ignore = "stub: governor::Governor"]
fn swap_and_recompute_follow_the_formula() {
    let g = Governor::new(COSTS, 2);
    assert_eq!(g.t_swap_ns(65_536), 80_000 + 32_768);
    assert_eq!(g.t_recompute_ns(16), 32_000);
    // 112.8 µs to swap vs 1.25 × 32 µs to recompute 16 tokens: recompute.
    assert_eq!(g.decide(65_536, 16), Decision::Recompute);
    // 112.8 µs to swap vs 1.25 × 128 µs to recompute 64 tokens: swap.
    assert_eq!(g.decide(65_536, 64), Decision::Swap);
    // 1 MiB slab of 4 tokens: 604.3 µs to swap vs 1.25 × 8 µs to recompute.
    assert_eq!(g.decide(1 << 20, 4), Decision::Recompute);
}

#[test]
#[ignore = "stub: governor::Governor"]
fn measured_bandwidth_replaces_the_table() {
    let mut g = Governor::new(COSTS, 2);
    for _ in 0..32 {
        g.record_fetch(65_536, 80_000 + 65_536); // 1 byte/ns measured, half the table
    }
    let t = g.t_swap_ns(65_536);
    assert!((80_000 + 60_000..=80_000 + 70_000).contains(&t), "{t}");
}

#[test]
#[ignore = "stub: governor::Governor"]
fn depth_starts_at_max_and_stays_in_range() {
    let mut g = Governor::new(COSTS, 3);
    assert_eq!(g.depth(), 3);
    for i in 0..200 {
        g.record_stall(if i % 2 == 0 { 5_000_000 } else { 0 });
        assert!(g.depth() <= 3);
    }
}

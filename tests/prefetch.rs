//! Layer-ahead prefetcher (src/prefetch.rs).

use sluice::prefetch::LayerAhead;
use sluice::workload::Workload;
use sluice::{AttentionShape, Geometry};

fn workload() -> Workload {
    let g = Geometry::new(4, 256, 16, 1024).unwrap();
    Workload::new(
        g,
        AttentionShape {
            sink_tokens: 4,
            window: 32,
        },
        64,
        16,
    )
    .unwrap()
}

#[test]
#[ignore = "stub: prefetch::LayerAhead::plan"]
fn plans_the_next_layers_reads_in_order() {
    let w = workload();
    let steps: Vec<_> = w.steps().collect();
    let at = &steps[4]; // token 64, layer 0
    assert_eq!(LayerAhead { depth: 1 }.plan(&w, at), w.reads(1, 64));
    let two = LayerAhead { depth: 2 }.plan(&w, at);
    assert_eq!(two, [w.reads(1, 64), w.reads(2, 64)].concat());
}

#[test]
#[ignore = "stub: prefetch::LayerAhead::plan"]
fn wraps_to_the_next_token_and_skips_what_the_step_reads() {
    let w = workload();
    let steps: Vec<_> = w.steps().collect();
    let last_layer = &steps[7]; // token 64, layer 3
    let plan = LayerAhead { depth: 1 }.plan(&w, last_layer);
    assert_eq!(plan, w.reads(0, 65));
    assert!(LayerAhead { depth: 0 }.plan(&w, last_layer).is_empty());
}

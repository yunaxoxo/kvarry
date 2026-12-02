//! The workload generator and geometry (finished code).

use kvarry::workload::Workload;
use kvarry::{AttentionShape, Geometry};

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
fn geometry_is_layer_major() {
    let g = Geometry::new(4, 256, 16, 1024).unwrap();
    assert_eq!(
        (g.slabs_per_layer(), g.slab_count(), g.slab_bytes()),
        (16, 64, 16_384)
    );
    assert_eq!(g.slab_of(2, 33), 2 * 16 + 2);
    assert_eq!((g.layer_of(34), g.first_token(34)), (2, 32));
}

#[test]
fn attention_ranges() {
    let a = AttentionShape {
        sink_tokens: 4,
        window: 32,
    };
    assert_eq!(a.ranges(100), [0..4, 69..101]);
    assert_eq!(a.ranges(10), [0..4, 4..11]); // the window starts after the sinks
    assert_eq!(a.ranges(2), [0..3, 3..3]);
}

#[test]
fn prefill_then_decode_layer_by_layer() {
    let w = workload();
    let steps: Vec<_> = w.steps().collect();
    assert_eq!(steps.len(), 4 + 16 * 4);
    assert!(
        steps[..4]
            .iter()
            .all(|s| s.prefill && s.reads.is_empty() && s.writes.len() == 64)
    );
    let first = &steps[4];
    assert_eq!((first.token, first.layer), (64, 0));
    // sinks in slab 0, window 33..=64 in slabs 2, 3, 4
    assert_eq!(first.reads, vec![0, 2, 3, 4]);
    assert_eq!(first.writes, vec![(4, 64)]);
    assert_eq!(steps[5].reads, vec![16, 18, 19, 20]);
}

#[test]
fn workloads_that_do_not_fit_are_refused() {
    let g = Geometry::new(1, 32, 16, 1024).unwrap();
    assert!(
        Workload::new(
            g,
            AttentionShape {
                sink_tokens: 1,
                window: 4
            },
            30,
            3
        )
        .is_err()
    );
}

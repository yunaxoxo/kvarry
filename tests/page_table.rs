//! Page table (src/page_table.rs). Remove each `#[ignore]` when you start the step.

use kvarry::page_table::{PageTable, SlabState};
use kvarry::{AttentionShape, Geometry};

fn table(budget_slabs: usize) -> (Geometry, PageTable) {
    let g = Geometry::new(2, 256, 16, 4096).unwrap();
    let t = PageTable::new(
        &g,
        AttentionShape {
            sink_tokens: 4,
            window: 32,
        },
        budget_slabs * g.slab_bytes(),
    );
    (g, t)
}

#[test]
#[ignore = "stub: page_table::PageTable"]
fn starts_unmapped_and_follows_legal_transitions() {
    let (_, mut t) = table(8);
    assert_eq!(t.state(5), SlabState::Unmapped);
    for s in [
        SlabState::Resident,
        SlabState::Stored,
        SlabState::Fetching,
        SlabState::Resident,
    ] {
        t.set_state(5, s);
        assert_eq!(t.state(5), s);
    }
}

#[test]
#[ignore = "stub: page_table::PageTable"]
#[should_panic(expected = "5")]
fn illegal_transitions_panic_naming_the_slab() {
    let (_, mut t) = table(8);
    t.set_state(5, SlabState::Fetching); // Unmapped -> Fetching is not legal
}

#[test]
#[ignore = "stub: page_table::PageTable"]
fn sinks_in_every_layer_and_the_current_layers_window_are_pinned() {
    let (g, mut t) = table(8);
    t.set_position(100, 1); // window 69..=100 in layer 1
    assert!(t.is_pinned(g.slab_of(0, 0)) && t.is_pinned(g.slab_of(1, 0)));
    assert!(t.is_pinned(g.slab_of(1, 70)) && t.is_pinned(g.slab_of(1, 100)));
    assert!(
        !t.is_pinned(g.slab_of(0, 70)),
        "another layer's window is not pinned"
    );
    assert!(!t.is_pinned(g.slab_of(1, 40)));
    t.set_position(200, 1);
    assert!(!t.is_pinned(g.slab_of(1, 70)));
}

#[test]
#[ignore = "stub: page_table::PageTable"]
fn victims_are_resident_unpinned_coldest_first() {
    let (g, mut t) = table(8);
    t.set_position(100, 0);
    let cold = g.slab_of(0, 20);
    let warm = g.slab_of(0, 40);
    let sink = g.slab_of(0, 0);
    for (i, s) in [cold, warm, sink].into_iter().enumerate() {
        t.set_state(s, SlabState::Resident);
        t.touch(s, i as u64);
    }
    assert_eq!(t.victims(g.slab_bytes()), vec![cold]);
    assert_eq!(t.victims(10 * g.slab_bytes()), vec![cold, warm]);
    assert!(t.victims(0).is_empty());
}

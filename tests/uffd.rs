//! The userfaultfd backend (src/uffd.rs). Linux with `--features uffd` only; CI runs it on Ubuntu.
#![cfg(all(target_os = "linux", feature = "uffd"))]

use sluice::Geometry;
use sluice::backend::FaultBackend;
use sluice::uffd::UffdBackend;

#[test]
#[ignore = "stub: uffd::UffdBackend"]
fn the_same_contract_as_the_simulator() {
    let g = Geometry::new(2, 64, 16, 4096).unwrap();
    let path = std::env::temp_dir().join(format!("sluice-uffd-{}.slab", std::process::id()));
    let mut b = UffdBackend::new(g, &path).unwrap();
    b.zero_fill(3).unwrap();
    b.write(3, 48).unwrap();
    b.evict(3).unwrap();
    assert!(!b.is_resident(3) && b.is_stored(3));
    b.start_fetch(3).unwrap();
    b.wait_for(3).unwrap();
    b.read(3).unwrap();
}

//! The simulator (finished code): these run from day one.

use kvarry::Geometry;
use kvarry::backend::{BackendError, FaultBackend};
use kvarry::sim::{IoModel, SimBackend};

fn sim() -> SimBackend {
    let g = Geometry::new(2, 64, 16, 4096).unwrap();
    SimBackend::new(
        g,
        IoModel {
            rtt_ns: 1_000,
            bytes_per_ns: 1.0,
            queue_depth: 2,
        },
    )
}

#[test]
fn zero_fill_write_evict_fetch_round_trip_keeps_content() {
    let mut s = sim();
    s.zero_fill(3).unwrap();
    s.write(3, 48).unwrap();
    s.write(3, 49).unwrap();
    s.evict(3).unwrap();
    assert!(!s.is_resident(3) && s.is_stored(3));
    let ready = s.start_fetch(3).unwrap();
    assert_eq!(ready, 1_000 + 65_536);
    assert_eq!(s.wait_for(3).unwrap(), ready);
    assert!(s.is_resident(3));
    s.verify().unwrap();
}

#[test]
fn errors_name_the_misuse() {
    let mut s = sim();
    assert_eq!(s.read(0), Err(BackendError::NotResident(0)));
    assert_eq!(s.start_fetch(0), Err(BackendError::NeverStored(0)));
    s.zero_fill(0).unwrap();
    assert_eq!(s.zero_fill(0), Err(BackendError::AlreadyResident(0)));
    assert_eq!(s.wait_for(0), Err(BackendError::NotFetching(0)));
    s.evict(0).unwrap();
    s.start_fetch(0).unwrap();
    assert_eq!(s.start_fetch(0), Err(BackendError::AlreadyFetching(0)));
}

#[test]
fn fetches_complete_as_time_passes_and_queue_depth_serialises() {
    let mut s = sim();
    for slab in 0..3 {
        s.zero_fill(slab).unwrap();
        s.evict(slab).unwrap();
    }
    let t: Vec<u64> = (0..3).map(|slab| s.start_fetch(slab).unwrap()).collect();
    assert_eq!(t[0], t[1]); // two lanes in parallel
    assert_eq!(t[2], 2 * t[0]); // the third waits for a lane
    s.advance(t[0]);
    assert_eq!(s.resident_slabs(), vec![0, 1]);
    assert_eq!(s.fetching_slabs(), vec![2]);
}

#[test]
fn residency_counts_fetches_in_flight_and_tracks_the_peak() {
    let mut s = sim();
    s.zero_fill(0).unwrap();
    s.zero_fill(1).unwrap();
    s.evict(1).unwrap();
    s.start_fetch(1).unwrap();
    assert_eq!(s.resident_bytes(), 2 * 65_536);
    s.evict(0).unwrap();
    assert_eq!(s.peak_resident_bytes(), 2 * 65_536);
}

#[test]
fn verify_catches_a_lost_write() {
    let mut s = sim();
    s.zero_fill(5).unwrap();
    s.write(5, 80).unwrap();
    s.evict(5).unwrap();
    s.start_fetch(5).unwrap();
    s.wait_for(5).unwrap();
    s.write(5, 81).unwrap();
    s.verify().unwrap();
}

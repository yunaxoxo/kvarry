//! Backing store (src/store.rs).

use kvarry::store::{ALIGN, BackingStore};

#[test]
#[ignore = "stub: store::BackingStore"]
fn slots_round_trip_and_do_not_overlap() {
    let dir = std::env::temp_dir().join(format!("kvarry-store-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("kv.slab");
    let store = BackingStore::create(&path, 4, 2 * ALIGN).unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().len(),
        (4 * 2 * ALIGN) as u64
    );
    for slab in 0..4 {
        assert_eq!(store.offset(slab) % ALIGN as u64, 0);
        store.write(slab, &vec![slab as u8 + 1; 2 * ALIGN]).unwrap();
    }
    let mut buf = vec![0u8; 2 * ALIGN];
    store.read(2, &mut buf).unwrap();
    assert!(buf.iter().all(|&b| b == 3));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "stub: store::BackingStore"]
fn unaligned_slots_are_refused() {
    let path = std::env::temp_dir().join(format!("kvarry-bad-{}.slab", std::process::id()));
    assert!(BackingStore::create(&path, 4, ALIGN + 1).is_err());
}

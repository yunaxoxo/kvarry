//! Phase 0 go/no-go gate for the transparent-paging headline (Linux, `--features uffd`).
//!
//! Prints the median and p99 cost of resolving one missing-page fault, and compares it with the
//! compute time of one layer step. Prefetch can hide a fault only if fetching and mapping a layer's
//! slabs fits inside the compute of the layers before it.

#[cfg(all(target_os = "linux", feature = "uffd"))]
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let compute_ns: u64 = std::env::var("SLUICE_COMPUTE_US")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300)
        * 1_000;
    match std::panic::catch_unwind(|| sluice::uffd::fault_cost_probe(64 * 1024, 2_000)) {
        Ok(Ok(c)) => {
            let per_step = 9 * c.median_ns; // about nine window slabs per layer step
            println!(
                "fault (64 KiB, UFFDIO_COPY from RAM): median {} ns, p99 {} ns",
                c.median_ns, c.p99_ns
            );
            println!(
                "nine faults per step: {} µs of {} µs compute",
                per_step / 1_000,
                compute_ns / 1_000
            );
            println!(
                "{}",
                if per_step * 4 < compute_ns {
                    "GO: the mechanism costs under a quarter of compute"
                } else {
                    "NO-GO at this compute time: measure a larger model, or batch faults"
                }
            );
        }
        Ok(Err(e)) => {
            eprintln!("fault_cost: {e} (try: sudo sysctl -w vm.unprivileged_userfaultfd=1)")
        }
        Err(_) => eprintln!("fault_cost: not built yet: uffd::fault_cost_probe"),
    }
}

#[cfg(not(all(target_os = "linux", feature = "uffd")))]
fn main() {
    eprintln!(
        "fault_cost: Linux only; run `cargo bench --features uffd --bench fault_cost` on Linux"
    );
}

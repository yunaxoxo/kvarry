# sluice

**Userspace `userfaultfd` & `mmap` Demand-Paged KV-Cache & Tensor Swapper in Rust**

*Virtualize working memory. Prefetch layers ahead. Never OOM on long context.*

`sluice` is a userspace virtual-memory manager and NVMe KV-cache swapper written in Rust on top of Linux `userfaultfd` and `mmap`. When long-context LLM inference or concurrent agent rollouts overflow physical RAM, default OS swap (`kswapd` / `zRAM`) thrashes blindly or triggers the OOM killer. `sluice` reserves a large virtual arena, intercepts missing-page faults in userspace, locks critical attention-sink pages in RAM, and asynchronously prefetches upcoming transformer layers off NVMe *before* compute threads touch them.

---

## Why `sluice`?

Offloading KV caches manually in model code adds intrusive tensor plumbing, while relying on generic OS swap causes severe tail-latency stalls because the kernel knows nothing about transformer execution order. `sluice` acts as a transparent, layer-aware memory gate between RAM and NVMe:

1. **Userspace `userfaultfd` Page-Fault Engine (`UFFDIO_COPY` / `UFFDIO_ZEROPAGE`):**
   Reserves a multi-gigabyte anonymous virtual address range (`MAP_NORESERVE`), registers `UFFDIO_REGISTER_MODE_MISSING`, and resolves missing KV slabs in userspace with `64 KB` super-slab coalescing.
2. **Layer-Ahead Predictive Prefetcher:**
   Exploits sequential transformer layer traversal ($L_0 \to L_1 \to \dots \to L_{n-1}$) to asynchronously read Layer $L_{k+2}$ KV pages from NVMe and map them via `UFFDIO_COPY` while compute is still executing Layer $L_k$—eliminating synchronous page-fault stalls.
3. **Attention-Sink Pinning & Single-Flight Fault Barrier:**
   Pins initial prompt sink pages $[0, S_{\text{sink}})$ and trailing local-window pages in physical RAM, while deduplicating concurrent page faults on in-flight prefetched slabs.
4. **Thrash Circuit Breaker & Swap-vs-Recompute Arbiter:**
   Monitors NVMe queue latency and RSS watermarks (`MADV_DONTNEED` reclamation), tripping a circuit breaker to trigger KV recomputation whenever NVMe page-in latency exceeds `tessera`'s compute cost estimate.
5. **Portable `madvise` Simulation Backend:**
   Includes a cross-platform `mmap` + `madvise` + latency-injector backend so deterministic concurrency tests and benchmarks run on any host without privileged `userfaultfd` sysctls.

---

## System Pipeline

```text
  [ Compute Thread Accesses Virtual KV Page (Layer L_k) ]
                             │
                Page Resident in Physical RAM?
                ┌────────────┴────────────┐
                │ YES                     │ NO (Missing Page Fault)
                ▼                         ▼
     Direct Hardware MMU        Kernel Suspends Thread & Posts
     Memory Access (0 ns)       UFFD_EVENT_PAGEFAULT to UFFD FD
                                          │
                                          ▼
                               ┌─────────────────────┐
                               │  sluice Fault Loop  │
                               │ - Single-Flight Join│
                               │ - NVMe Slab Read    │
                               │ - ioctl UFFDIO_COPY │
                               └──────────┬──────────┘
                                          │
                                          ▼
                               Async Prefetch Triggered
                               for Layer L_{k+1}, L_{k+2}
```

---

## Repository Structure

```text
sluice/
├── Cargo.toml                  # Linux `userfaultfd` core crate + portable simulator
├── src/
│   ├── lib.rs                  # Public virtual KV-arena API & telemetry structs
│   ├── uffd_engine.rs          # `mmap` reservation, `UFFDIO_REGISTER` & `epoll` fault loop
│   ├── page_table.rs           # KV-slab state machine, residency bitmap & sink pinning
│   ├── nvme_store.rs           # Page-aligned NVMe backing file & `MADV_DONTNEED` sweeper
│   ├── prefetcher.rs           # Layer-ahead stride predictor & single-flight barrier
│   ├── governor.rs             # Thrash Circuit Breaker & swap-vs-recompute arbiter
│   └── sim_backend.rs          # Portable `madvise` + latency-emulated test backend
├── benches/
│   └── pager_bench.rs          # Baseline swap vs. reactive vs. layer-ahead prefetch bench
├── tests/
│   ├── fault_race.rs           # Concurrent `MADV_DONTNEED` eviction vs. `UFFDIO_COPY` tests
│   └── rss_ceiling.rs          # Verifies strict physical RSS cap under 4x oversubscription
└── web/                        # Live Page-Residency & Fault-Latency Cockpit
```

---

## Local Development Setup

### Prerequisites
* **Rust 1.78+** (via `rustup`)
* **Linux Kernel 5.11+** (for `userfaultfd` mode; macOS/Windows/containers use `--features sim-backend`)
* **Node.js 20+** (optional, for the `web/` Page-Residency Cockpit)

### 1. Clone & Build
```bash
git clone [https://github.com/yunaxoxo/sluice.git](https://github.com/yunaxoxo/sluice.git)
cd sluice
cargo build --release
```

### 2. Run Concurrency, RSS Ceiling & Prefetch Benchmarks
```bash
# Run single-flight fault race & RSS watermark tests
cargo test --no-fail-fast

# Benchmark baseline swap vs. reactive vs. layer-ahead prefetch (4x oversubscription)
cargo bench --bench pager_bench
```

### 3. Launch Live Page-Residency Cockpit
```bash
cargo run --release -- serve --port 8780
cd web && npm install && npm run dev
```

---

## CI Verification Gates

| Metric | Target |
| :--- | :--- |
| Unpredicted missing-page fault resolution (`UFFDIO_COPY`, 64 KB slab) | $< 120\,\mu\text{s}$ (NVMe) |
| Synchronous fault stall reduction with `prefetch_depth = 2` | $\ge 75\%$ vs. reactive |
| Attention-sink & active-window page-miss rate | `0.0%` (strictly pinned) |
| Physical RSS adherence under 4x virtual oversubscription | $\le \text{Budget}_{\text{RAM}} + 2\%$ |

---

## Author & License

* **Frendzo Charles Pelagio** — Core Systems Architecture & Implementation
* **License** — Refer to the repository's `LICENSE` file for terms and conditions.

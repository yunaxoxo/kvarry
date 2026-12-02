# kvarry

**A userspace demand pager for transformer KV caches: layer-ahead prefetch, attention-sink pinning, and swap-or-recompute, in Rust.**

When a long context's KV cache does not fit in RAM, the operating system's swap knows nothing about how a
transformer reads it and stalls compute on every miss. kvarry pages KV slabs between RAM and NVMe itself. It knows
that decoding visits the layers in order, so while layer *k* computes it fetches what layers *k+1* and *k+2* will read;
it keeps the attention-sink slabs and the current layer's window in RAM; and when the drive is the bottleneck it can
choose to recompute a slab instead of reading it.

The pager is written once against a `FaultBackend` trait and runs on two machines:

```
                         ┌──────────────────────────────┐
  workload ──▶ Pager ───▶│ FaultBackend                 │
  (layer by layer:       │  sim   any OS, deterministic: │  virtual clock, modelled NVMe queue,
   sinks + window)       │        the tests and benches │  content fingerprints on every slab
     │                   │  uffd  Linux, real faults:   │  mmap + userfaultfd (UFFDIO_COPY /
     ▼                   │        --features uffd       │  ZEROPAGE), MADV_DONTNEED, backing file
  page table · prefetch  └──────────────────────────────┘
  · governor (cost table: costs/*.json)
```

**Where it is going.** KV-cache offloading is crowded, and every system in it changes the inference engine. kvarry's
bet is transparent paging: an `LD_PRELOAD` shim (`preload/`) that backs the KV cache of an *unmodified* CPU inference
program, such as llama.cpp, with the `userfaultfd` arena, so layer-ahead prefetch works with no changes to the model
code. A Linux feasibility gate comes first: `cargo bench --features uffd --bench fault_cost` measures what one fault
costs and prints GO or NO-GO.

**Status.** The geometry, workload generator, simulator, report, CLI, tests and cockpit are complete. The paging
logic is being written by hand as a learning project: the page table, the prefetcher, the governor, the pager's
step, the backing store and the `userfaultfd` backend. Until then `kvarry` names the piece it is waiting for, and the
cockpit shows a bundled sample.

| Part | State |
|---|---|
| Geometry, workload, simulator, report, CLI, cockpit, tests, CI | complete |
| Page table: states, pinning, victims (`src/page_table.rs`) | in progress |
| Layer-ahead prefetcher (`src/prefetch.rs`) | in progress |
| Governor: thrash breaker, swap-or-recompute (`src/governor.rs`) | in progress |
| The pager's step (`src/pager.rs`) | in progress |
| Page-aligned backing file (`src/store.rs`) | in progress |
| `userfaultfd` backend (`src/uffd.rs`, Linux) | in progress |
| Fault-cost gate (`benches/fault_cost.rs`, Linux) | in progress |
| `LD_PRELOAD` shim for unmodified inference (`preload/`, Linux) | planned |

## The workload

Prefill writes every prompt token's K and V, layer by layer. Each generated token then visits the layers in order; at
each layer it reads the slabs holding the first `sink` tokens and the last `window` tokens (StreamingLLM-style
attention) and writes its own. A slab holds `tokens-per-slab` tokens of one layer; slabs are numbered layer by layer.

| Rule | What it means |
|---|---|
| Budget | Resident slabs plus fetches in flight never exceed the RAM budget, at any instant. |
| Pins | Sink slabs in every layer and the current layer's window are never evicted. Other layers' windows stream through RAM. |
| Content | A slab holds exactly what was written to it, however many times it was evicted and fetched; the simulator checks it. |
| Swap or recompute | Fetch unless `rtt + bytes / bandwidth` exceeds `kappa` times the recompute cost (`costs/default.json`). |

## Quick start

```bash
cargo test                          # tests for unwritten pieces are ignored and name the piece
cargo test -- --ignored             # your to-do list: these fail until the piece exists
cargo run -- compare                # reactive vs layer-ahead on the simulator
cargo bench --bench pager_bench     # the same at budgets of 30, 40, 60 slabs and depths 0 to 2, with wall time
cargo run -- compare --out web/public/trace.json && (cd web && npm install && npm run dev)
```

On Linux, `cargo test --features uffd` also builds the `userfaultfd` backend
(`sudo sysctl -w vm.unprivileged_userfaultfd=1` to run it unprivileged).

## Command line

`kvarry run` (one configuration) and `kvarry compare` (reactive, then layer-ahead) write a JSON trace to standard
output or `--out FILE`. Messages go to standard error. Exit codes: `0` success, `1` an error (including an unwritten
piece, named), `2` usage.

| Option | Default | Meaning |
|---|---|---|
| `--layers`, `--tokens`, `--tokens-per-slab`, `--bytes-per-token` | 8, 1024, 16, 4096 | arena geometry (64 KiB slabs) |
| `--prompt`, `--decode` | 256, 128 | tokens prefilled, tokens generated |
| `--sink`, `--window` | 4, 128 | attention shape |
| `--budget-kb` | 2560 | RAM budget (40 slabs; every layer's window would need 80) |
| `--depth` | 2 | layers to prefetch ahead |
| `--compute-us` | 300 | compute time of one layer for one token |
| `--recompute` | off | let the governor recompute instead of fetching |
| `--costs` | `preload/` | the `LD_PRELOAD` shim crate (Linux); exports nothing until written |
| `costs/default.json` | NVMe round trip and bandwidth, recompute cost, `kappa` |

```bash
cargo run -q -- compare | jq '.runs[] | {name, faults: .summary.faults, stall_ms: (.summary.stall_ns_total / 1e6)}'
```

## Layout

| Path | Holds |
|---|---|
| `src/lib.rs` | geometry and attention shape |
| `src/backend.rs` | the `FaultBackend` trait |
| `src/sim.rs` | the deterministic machine |
| `src/workload.rs`, `src/report.rs` | access traces; outcomes, percentiles, the JSON trace |
| `src/page_table.rs`, `src/prefetch.rs`, `src/governor.rs`, `src/pager.rs` | the paging logic |
| `src/store.rs`, `src/uffd.rs` | the backing file and the Linux backend |
| `src/main.rs` | the CLI |
| `preload/` | the `LD_PRELOAD` shim crate (Linux); exports nothing until written |
| `costs/default.json` | illustrative costs; measure your own drive |
| `tests/` | one file per module; tests for unwritten pieces are `#[ignore]`d |
| `benches/pager_bench.rs` | the budget × depth table, simulated stall and the pager's wall time |
| `web/` | the cockpit: React and TypeScript, reading `public/trace.json` or its sample |

## Cockpit

The runs side by side (faults, joined prefetches, stall total and per-step p50 and p99, evictions, prefetches, peak RAM
against the budget, with the better run marked where lower is better), both runs' maps of where every slab was after every step (pinned, resident, fetching, on NVMe, faulted), stacked on
one time axis with layers labelled L0 upward so the stalls line up, and beside each map a reading of what that run
touched, waited for and moved at the step you click or scrub to (the slider stays in view while you scroll the maps,
and a guide line follows the pointer); it opens on the first step that stalled.

## Author & License

* **Frendzo Charles Pelagio** — Core Systems Architecture & Implementation
* **License** — Refer to the repository's `LICENSE` file for terms and conditions.

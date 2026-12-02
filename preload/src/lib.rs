//! # sluice-preload: transparent KV paging for unmodified inference. **Yours to implement** (capstone E.4).
//!
//! Loaded with `LD_PRELOAD`, this library sits in front of the process's
//! `mmap` (and `malloc`/`posix_memalign` for large blocks), recognises the
//! allocation that holds the KV cache of an unmodified CPU inference program
//! (llama.cpp is the target), and returns an address inside a sluice
//! `userfaultfd` arena instead. From then on the program's own reads and
//! writes fault into sluice, which pages and prefetches layer by layer.
//!
//! Deliberately, nothing is exported yet. An `mmap` interposer that panics,
//! allocates, or recurses breaks every process it is loaded into, so the
//! exported symbols arrive only with your implementation and its tests.
//!
//! Rules for the shim:
//! * Never panic, never allocate on the interposed path, never call back into
//!   an interposed function; resolve the real ones with `dlsym(RTLD_NEXT, ...)`.
//! * Pass through every allocation that is not the KV cache, unchanged.
//! * Any error falls back to the real allocator: the program must run exactly
//!   as without the shim, only slower or faster.

#[cfg(target_os = "linux")]
pub mod classify;

//! Recognising the KV-cache allocation. **Yours to implement.**

// TODO(you): delete once the stub is implemented.
#![allow(unused_variables, dead_code)]

/// What the shim knows, from the environment (`SLUICE_KV_BYTES`, `SLUICE_KV_TOLERANCE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expect {
    /// The KV cache's size for this model and context length, computed by the user's
    /// launcher: `2 × layers × context × kv_heads × head_dim × bytes_per_element`.
    pub kv_bytes: usize,
    /// How far an allocation may differ (alignment, padding), in bytes.
    pub tolerance: usize,
}

/// Is an allocation of `len` bytes the KV cache?
///
/// Contract: true for exactly one allocation per process (the first match); a
/// wrong `true` puts something that is not KV behind the pager, so when unsure
/// return false. Pure, allocation-free, cannot panic.
///
/// Hint: what else in llama.cpp is about as large (the model weights when
/// mapped, the compute buffer), and what distinguishes them: size, flags,
/// file-backed vs anonymous?
pub fn is_kv_allocation(len: usize, anonymous: bool, expect: Expect) -> bool {
    todo!("classify::is_kv_allocation")
}

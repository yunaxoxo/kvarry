//! Transformer-shaped access traces. **Finished.**
//!
//! Prefill writes every prompt token's K and V, layer by layer. Each decode
//! step then visits the layers in order; at layer `l` it reads the slabs that
//! token `t` attends to (attention sinks plus a recent window, see
//! [`AttentionShape`]) and writes token `t` into its slab. The order of layers
//! inside a step is what a layer-ahead prefetcher exploits.

use serde::{Deserialize, Serialize};

use crate::{AttentionShape, Geometry, SlabId};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workload {
    pub geometry: Geometry,
    pub attention: AttentionShape,
    pub prompt_tokens: usize,
    pub decode_tokens: usize,
}

/// One layer's work for one token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    /// The token being produced (for prefill, the last prompt token).
    pub token: usize,
    pub layer: usize,
    pub prefill: bool,
    /// Slabs read, ascending, no duplicates.
    pub reads: Vec<SlabId>,
    /// `(slab, token)` writes, in token order.
    pub writes: Vec<(SlabId, usize)>,
}

impl Workload {
    pub fn new(
        geometry: Geometry,
        attention: AttentionShape,
        prompt_tokens: usize,
        decode_tokens: usize,
    ) -> Result<Self, String> {
        if prompt_tokens == 0 {
            return Err("prompt_tokens must be at least 1".into());
        }
        if prompt_tokens + decode_tokens > geometry.tokens {
            return Err(format!(
                "{} prompt + {} decode tokens exceed the arena's {} tokens",
                prompt_tokens, decode_tokens, geometry.tokens
            ));
        }
        Ok(Self {
            geometry,
            attention,
            prompt_tokens,
            decode_tokens,
        })
    }

    /// The slabs layer `layer` reads when producing token `t`.
    pub fn reads(&self, layer: usize, t: usize) -> Vec<SlabId> {
        let mut slabs: Vec<SlabId> = self
            .attention
            .ranges(t)
            .into_iter()
            .flat_map(|r| r.map(|tok| self.geometry.slab_of(layer, tok)))
            .collect();
        slabs.dedup(); // ranges are ascending, so equal slabs are adjacent
        slabs
    }

    pub fn steps(&self) -> impl Iterator<Item = Step> + '_ {
        let g = &self.geometry;
        let prefill = (0..g.layers).map(move |layer| Step {
            token: self.prompt_tokens - 1,
            layer,
            prefill: true,
            reads: Vec::new(),
            writes: (0..self.prompt_tokens)
                .map(|tok| (g.slab_of(layer, tok), tok))
                .collect(),
        });
        let decode =
            (self.prompt_tokens..self.prompt_tokens + self.decode_tokens).flat_map(move |t| {
                (0..g.layers).map(move |layer| Step {
                    token: t,
                    layer,
                    prefill: false,
                    reads: self.reads(layer, t),
                    writes: vec![(g.slab_of(layer, t), t)],
                })
            });
        prefill.chain(decode)
    }
}

//! A deterministic machine. **Finished.**
//!
//! Virtual time, modelled NVMe latency, exact residency accounting, and a
//! content check: every slab carries a fingerprint of the tokens written into
//! it, saved on eviction and restored on fetch. [`SimBackend::verify`] then
//! proves that no write was lost across any number of evictions.

use std::collections::BTreeMap;

use crate::backend::{BackendError, FaultBackend, Result};
use crate::{Geometry, SlabId};

/// NVMe model: a fixed round trip plus bytes over bandwidth, one queue of depth `queue_depth`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IoModel {
    pub rtt_ns: u64,
    pub bytes_per_ns: f64,
    pub queue_depth: usize,
}

impl Default for IoModel {
    fn default() -> Self {
        Self {
            rtt_ns: 80_000,
            bytes_per_ns: 3.0,
            queue_depth: 8,
        }
    }
}

impl IoModel {
    pub fn transfer_ns(&self, bytes: usize) -> u64 {
        self.rtt_ns + (bytes as f64 / self.bytes_per_ns).ceil() as u64
    }
}

pub struct SimBackend {
    geometry: Geometry,
    io: IoModel,
    now: u64,
    resident: BTreeMap<SlabId, u64>,
    stored: BTreeMap<SlabId, u64>,
    fetching: BTreeMap<SlabId, u64>,
    expected: BTreeMap<SlabId, u64>,
    queue_free_at: Vec<u64>,
    peak_bytes: usize,
}

fn mix(fingerprint: u64, token: usize) -> u64 {
    (fingerprint ^ (token as u64).wrapping_add(0x9E37_79B9_7F4A_7C15))
        .wrapping_mul(0xBF58_476D_1CE4_E5B9)
}

impl SimBackend {
    pub fn new(geometry: Geometry, io: IoModel) -> Self {
        let depth = io.queue_depth.max(1);
        Self {
            geometry,
            io,
            now: 0,
            resident: BTreeMap::new(),
            stored: BTreeMap::new(),
            fetching: BTreeMap::new(),
            expected: BTreeMap::new(),
            queue_free_at: vec![0; depth],
            peak_bytes: 0,
        }
    }

    pub fn io(&self) -> IoModel {
        self.io
    }

    /// The most RAM ever in use, at any instant (not only between steps).
    pub fn peak_resident_bytes(&self) -> usize {
        self.peak_bytes
    }

    fn note_peak(&mut self) {
        self.peak_bytes = self.peak_bytes.max(self.resident_bytes());
    }

    /// Every slab ever written holds exactly what was written to it, wherever it lives now.
    pub fn verify(&self) -> std::result::Result<(), String> {
        for (&slab, &want) in &self.expected {
            let have = self.resident.get(&slab).or_else(|| self.stored.get(&slab));
            if have != Some(&want) {
                return Err(format!(
                    "slab {slab}: content lost (have {have:?}, want {want})"
                ));
            }
        }
        Ok(())
    }

    fn complete_until(&mut self, t: u64) {
        let done: Vec<SlabId> = self
            .fetching
            .iter()
            .filter(|&(_, &at)| at <= t)
            .map(|(&s, _)| s)
            .collect();
        for slab in done {
            self.fetching.remove(&slab);
            let content = self.stored[&slab];
            self.resident.insert(slab, content);
        }
    }
}

impl FaultBackend for SimBackend {
    fn geometry(&self) -> &Geometry {
        &self.geometry
    }

    fn now_ns(&self) -> u64 {
        self.now
    }

    fn advance(&mut self, ns: u64) {
        self.now += ns;
        self.complete_until(self.now);
    }

    fn is_resident(&self, slab: SlabId) -> bool {
        self.resident.contains_key(&slab)
    }

    fn is_fetching(&self, slab: SlabId) -> bool {
        self.fetching.contains_key(&slab)
    }

    fn is_stored(&self, slab: SlabId) -> bool {
        self.stored.contains_key(&slab)
    }

    fn resident_slabs(&self) -> Vec<SlabId> {
        self.resident.keys().copied().collect()
    }

    fn fetching_slabs(&self) -> Vec<SlabId> {
        self.fetching.keys().copied().collect()
    }

    fn resident_bytes(&self) -> usize {
        (self.resident.len() + self.fetching.len()) * self.geometry.slab_bytes()
    }

    fn zero_fill(&mut self, slab: SlabId) -> Result<()> {
        if self.is_resident(slab) || self.is_fetching(slab) {
            return Err(BackendError::AlreadyResident(slab));
        }
        if self.is_stored(slab) {
            return Err(BackendError::Io(format!(
                "slab {slab} is stored; fetch it, do not zero it"
            )));
        }
        self.resident.insert(slab, 0);
        self.expected.entry(slab).or_insert(0);
        self.note_peak();
        Ok(())
    }

    fn start_fetch(&mut self, slab: SlabId) -> Result<u64> {
        if self.is_resident(slab) {
            return Err(BackendError::AlreadyResident(slab));
        }
        if self.is_fetching(slab) {
            return Err(BackendError::AlreadyFetching(slab));
        }
        if !self.is_stored(slab) {
            return Err(BackendError::NeverStored(slab));
        }
        // The earliest free queue slot serves the request.
        let lane = (0..self.queue_free_at.len())
            .min_by_key(|&i| self.queue_free_at[i])
            .expect("queue depth is at least 1");
        let start = self.queue_free_at[lane].max(self.now);
        let ready = start + self.io.transfer_ns(self.geometry.slab_bytes());
        self.queue_free_at[lane] = ready;
        self.fetching.insert(slab, ready);
        self.note_peak();
        Ok(ready)
    }

    fn wait_for(&mut self, slab: SlabId) -> Result<u64> {
        let ready = *self
            .fetching
            .get(&slab)
            .ok_or(BackendError::NotFetching(slab))?;
        let waited = ready.saturating_sub(self.now);
        self.advance(waited);
        Ok(waited)
    }

    fn evict(&mut self, slab: SlabId) -> Result<()> {
        let content = self
            .resident
            .remove(&slab)
            .ok_or(BackendError::NotResident(slab))?;
        // Write-back is modelled as free: it is asynchronous and off the critical path.
        self.stored.insert(slab, content);
        Ok(())
    }

    fn read(&mut self, slab: SlabId) -> Result<()> {
        if self.is_resident(slab) {
            Ok(())
        } else {
            Err(BackendError::NotResident(slab))
        }
    }

    fn write(&mut self, slab: SlabId, token: usize) -> Result<()> {
        let content = self
            .resident
            .get_mut(&slab)
            .ok_or(BackendError::NotResident(slab))?;
        *content = mix(*content, token);
        self.expected.insert(slab, *content);
        Ok(())
    }
}

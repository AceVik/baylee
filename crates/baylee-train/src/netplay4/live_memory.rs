//! Lossless paging of a live seat's recurrent tensor. The live player keeps
//! its knowledge, policy, guards and observation history throughout the lease.

use super::{BTreeMap, MAX_SEATS, NetPlayer4, PlayerId, RECURRENT_SLOTS};
use anyhow::{Context as _, ensure};
use baylee_driver::SnapshottableState;
use sha2::{Digest as _, Sha256};
use zeroize::Zeroize as _;

const MAGIC: &[u8; 5] = b"BLH4\x01";
const HEADER: usize = MAGIC.len() + 4 + 1;

/// One initialized live player's H, moved to the pager without quantization.
#[derive(Clone)]
pub struct LiveMemory4 {
    h_states: BTreeMap<u8, Vec<f32>>,
    owner: Option<[u8; 32]>,
}

fn elements(width: usize) -> anyhow::Result<usize> {
    ensure!((1..=8192).contains(&width), "invalid live memory width");
    Ok(RECURRENT_SLOTS * width)
}

fn checksum(owner: [u8; 32], bytes: &[u8]) -> [u8; 32] {
    Sha256::new()
        .chain_update(owner)
        .chain_update(bytes)
        .finalize()
        .into()
}

impl NetPlayer4 {
    /// The pager's `d_model`, with nine recurrent slots per seat.
    #[must_use]
    pub const fn live_memory_width(&self) -> usize {
        self.d_model
    }

    // The single knowledge entry lives in its own tree allocation throughout
    // the lease, even if the player moves. Its address is used only for local
    // identity, never dereferenced or persisted. Two identical decks at the
    // same seat and cursor must not accept one another's memory.
    fn live_memory_owner(&self, seat: u8) -> Option<[u8; 32]> {
        let knowledge = self.knowledge.get(&seat)?;
        if self.knowledge.len() != 1 || knowledge.viewer.get() != seat {
            return None;
        }
        let mut stamp = Sha256::new();
        stamp.update(std::ptr::from_ref(knowledge).addr().to_le_bytes());
        stamp.update([seat]);
        stamp.update(knowledge.cursor.to_le_bytes());
        stamp.update(self.rng.state().to_le_bytes());
        stamp.update(self.model_identity.onnx_sha256.as_bytes());
        Some(stamp.finalize().into())
    }

    /// Move H out between live steps. Restore it before any observation or answer.
    #[must_use]
    pub fn take_live_memory(&mut self) -> LiveMemory4 {
        let owner = self
            .h_states
            .keys()
            .next()
            .and_then(|&s| self.live_memory_owner(s));
        LiveMemory4 {
            h_states: std::mem::take(&mut self.h_states),
            owner,
        }
    }

    /// Return the original FP32 allocation to the player, or an exact SSD copy.
    ///
    /// # Errors
    /// Rejects an occupied player, changed owner or cursor, or invalid tensor.
    pub fn put_live_memory(&mut self, mut snapshot: LiveMemory4) -> anyhow::Result<()> {
        ensure!(self.h_states.is_empty(), "live memory already present");
        snapshot.validate(self.d_model)?;
        let (seat, _) = snapshot.row()?;
        ensure!(
            self.live_memory_owner(seat) == snapshot.owner,
            "live memory belongs to a different player or observation"
        );
        self.h_states = std::mem::take(&mut snapshot.h_states);
        Ok(())
    }
}

impl LiveMemory4 {
    fn row(&self) -> anyhow::Result<(u8, &[f32])> {
        ensure!(self.h_states.len() == 1, "expected exactly one live seat");
        let (&seat, row) = self
            .h_states
            .first_key_value()
            .context("missing live seat")?;
        Ok((seat, row))
    }
}

impl SnapshottableState for LiveMemory4 {
    // Only the owner stamp and a checksum stay in RAM. The outer store also
    // binds each file to the scheduler's session ID and generation.
    type ColdMeta = ([u8; 32], [u8; 32]);

    fn pack_fp16_in_ram(&mut self) {
        // The generic pool calls this unconditionally. Live H stays FP32.
    }

    fn validate(&self, d_model: usize) -> anyhow::Result<()> {
        let (seat, h) = self.row()?;
        ensure!(
            self.owner.is_some() && usize::from(seat) < MAX_SEATS,
            "invalid live seat"
        );
        ensure!(h.len() == elements(d_model)?, "invalid live tensor length");
        ensure!(h.iter().all(|v| v.is_finite()), "non-finite live tensor");
        Ok(())
    }

    fn approx_ram_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .h_states
                .values()
                .map(|h| h.capacity() * size_of::<f32>())
                .sum::<usize>()
    }

    fn observed_value(&self, _seat: PlayerId) -> Option<f32> {
        // The value head remains owned by the live player.
        None
    }

    fn zeroize_sensitive(&mut self) {
        for row in self.h_states.values_mut() {
            row.zeroize();
        }
        self.h_states.clear();
        self.owner.zeroize();
    }

    fn to_cold_wire_into(
        &mut self,
        d_model: usize,
        out: &mut Vec<u8>,
    ) -> anyhow::Result<Self::ColdMeta> {
        self.validate(d_model)?;
        let (seat, h) = self.row()?;
        let owner = self.owner.context("missing live memory owner")?;
        // Leave the hot state intact until the store has committed the write.
        out.clear();
        out.reserve(HEADER + std::mem::size_of_val(h));
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&u32::try_from(d_model)?.to_le_bytes());
        out.push(seat);
        for value in h {
            out.extend_from_slice(&value.to_le_bytes());
        }
        Ok((owner, checksum(owner, out)))
    }

    fn from_cold_wire_and_meta(
        bytes: &[u8],
        d_model: usize,
        (owner, digest): Self::ColdMeta,
    ) -> anyhow::Result<Self> {
        let len = elements(d_model)?;
        ensure!(
            bytes.len() == HEADER + len * size_of::<f32>()
                && bytes.starts_with(MAGIC)
                && bytes[MAGIC.len()..HEADER - 1] == u32::try_from(d_model)?.to_le_bytes(),
            "invalid live memory page"
        );
        let seat = bytes[HEADER - 1];
        ensure!(usize::from(seat) < MAX_SEATS, "invalid live seat");
        ensure!(
            checksum(owner, bytes) == digest,
            "live memory checksum mismatch"
        );
        let mut h = Vec::with_capacity(len);
        for word in bytes[HEADER..].chunks_exact(size_of::<f32>()) {
            h.push(f32::from_le_bytes(word.try_into()?));
        }
        let snapshot = Self {
            h_states: BTreeMap::from([(seat, h)]),
            owner: Some(owner),
        };
        snapshot.validate(d_model)?;
        Ok(snapshot)
    }
}

impl Drop for LiveMemory4 {
    fn drop(&mut self) {
        self.zeroize_sensitive();
    }
}

#[cfg(test)]
mod tests {
    use super::{LiveMemory4, NetPlayer4, PlayerId, SnapshottableState};

    fn player() -> NetPlayer4 {
        let mut net = NetPlayer4::without_graphs(11, 4);
        net.init_own_seat(PlayerId::new(1), &[], &[None, None])
            .unwrap();
        let h = net.h_states.get_mut(&1).unwrap();
        h[..5].copy_from_slice(&[f32::from_bits(1), -0.0, 1.000_001, f32::MIN, f32::MAX]);
        net
    }

    #[test]
    fn live_memory_survives_evict_and_resume() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let mut cfg = baylee_driver::MuxConfig4::new(dir.path().join("private"), 4);
        cfg.max_hot_sessions = 1;
        cfg.zeroize_on_evict = true;
        let pool = baylee_driver::SharedSessionPool4::new(cfg)?;
        let mut net = player();
        let mut other = player();
        let expected = net.h_states[&1]
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>();
        let mut first = pool.insert(net.take_live_memory())?;
        let _second = pool.insert(other.take_live_memory())?;
        assert_eq!(pool.stats()?.cold_sessions, 1);
        let mut active = first.take()?;
        let saved = std::mem::replace(&mut *active, net.take_live_memory());
        net.put_live_memory(saved)?;
        assert!(net.h_states[&1].iter().map(|x| x.to_bits()).eq(expected));
        *active = net.take_live_memory();
        active.put()?;
        assert_eq!(pool.stats()?.cold_ssd_page_ins, 1);
        Ok(())
    }

    #[test]
    fn live_memory_preserves_every_bit_in_ram_and_on_disk() -> anyhow::Result<()> {
        let mut net = player();
        let width = net.live_memory_width();
        let expected: Vec<_> = net.h_states[&1].iter().map(|x| x.to_bits()).collect();
        let address = net.h_states[&1].as_ptr();
        let mut hot = net.take_live_memory();
        assert!(net.h_states.is_empty());
        hot.pack_fp16_in_ram();
        net.put_live_memory(hot)?;
        assert_eq!(net.h_states[&1].as_ptr(), address);
        let mut hot = net.take_live_memory();
        let mut bytes = vec![9; 500];
        let meta = hot.to_cold_wire_into(width, &mut bytes)?;
        hot.validate(width)?;
        drop(hot);
        let cold = LiveMemory4::from_cold_wire_and_meta(&bytes, width, meta)?;
        net.put_live_memory(cold)?;
        assert!(net.h_states[&1].iter().map(|x| x.to_bits()).eq(expected));
        Ok(())
    }

    #[test]
    fn live_memory_rejects_bad_pages_and_nonfinite_values() -> anyhow::Result<()> {
        let mut hot = player().take_live_memory();
        let mut bytes = Vec::new();
        let meta = hot.to_cold_wire_into(4, &mut bytes)?;
        let decode = |raw: &[u8], width| LiveMemory4::from_cold_wire_and_meta(raw, width, meta);
        assert!(decode(&bytes[..bytes.len() - 1], 4).is_err());
        assert!(decode(&bytes, 5).is_err());
        assert!(decode(&bytes, usize::MAX).is_err());
        *bytes.last_mut().unwrap() ^= 1;
        assert!(decode(&bytes, 4).is_err());
        hot.h_states.get_mut(&1).unwrap()[0] = f32::NAN;
        assert!(hot.to_cold_wire_into(4, &mut bytes).is_err());
        Ok(())
    }

    #[test]
    fn live_memory_rejects_a_foreign_stale_or_duplicate_lease() -> anyhow::Result<()> {
        let mut a = player();
        let mut b = player();
        let first = a.take_live_memory();
        let second = b.take_live_memory();
        assert!(a.put_live_memory(second.clone()).is_err());
        assert!(a.h_states.is_empty());
        a.put_live_memory(first.clone())?;
        assert!(a.put_live_memory(first).is_err());
        b.knowledge.get_mut(&1).unwrap().cursor += 1;
        assert!(b.put_live_memory(second).is_err());
        Ok(())
    }
}

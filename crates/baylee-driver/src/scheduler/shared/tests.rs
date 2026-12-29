use std::time::{Duration, Instant};

use baylee_core::ids::PlayerId;

use crate::{MuxConfig4, SharedSessionPool4, SnapshottableState};

#[derive(Clone)]
struct Snapshot {
    owner: usize,
    bytes: Vec<u8>,
}

impl Snapshot {
    fn new(owner: usize, len: usize) -> Self {
        let mut bytes = vec![0; len];
        bytes[..8].copy_from_slice(&u64::try_from(owner).unwrap().to_le_bytes());
        Self { owner, bytes }
    }
}

impl SnapshottableState for Snapshot {
    type ColdMeta = usize;

    fn pack_fp16_in_ram(&mut self) {}

    fn validate(&self, _: usize) -> anyhow::Result<()> {
        anyhow::ensure!(self.bytes.len() >= 8, "truncated synthetic snapshot");
        Ok(())
    }

    fn approx_ram_bytes(&self) -> usize {
        size_of::<Self>() + self.bytes.len()
    }

    fn observed_value(&self, _: PlayerId) -> Option<f32> {
        None
    }

    fn zeroize_sensitive(&mut self) {
        self.bytes.fill(0);
    }

    fn to_cold_wire_into(&mut self, _: usize, out: &mut Vec<u8>) -> anyhow::Result<usize> {
        out.extend_from_slice(&self.bytes);
        Ok(std::mem::take(&mut self.owner))
    }

    fn from_cold_wire_and_meta(bytes: &[u8], width: usize, owner: usize) -> anyhow::Result<Self> {
        let state = Self {
            owner,
            bytes: bytes.to_vec(),
        };
        state.validate(width)?;
        Ok(state)
    }
}

#[test]
fn pinned_capacity_abort_and_invalid_put_release_exactly_one_slot() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut config = MuxConfig4::new(dir.path().join("private"), 1);
    config.max_hot_sessions = 1;
    config.max_total_sessions = 2;
    config.max_hot_ram_bytes = 65_536;
    let pool = SharedSessionPool4::new(config)?;
    assert!(pool.insert(Snapshot::new(1, 65_536)).is_err());
    let mut first = pool.insert(Snapshot::new(1, 64))?;
    let mut second = pool.insert(Snapshot::new(2, 64))?;
    assert!(pool.insert(Snapshot::new(3, 64)).is_err());
    let active = second.take()?;
    assert!(first.take().is_err());
    assert_eq!(pool.stats()?.cold_sessions, 1);
    drop(active);
    assert!(second.take().is_err());
    let mut restored = first.take()?;
    assert_eq!(restored.owner, 1);
    restored.bytes.clear();
    assert!(restored.put().is_err());
    assert!(first.take().is_err());
    let mut third = pool.insert(Snapshot::new(3, 64))?;
    assert_ne!(third.id(), first.id());
    drop((first, second));
    let mut growing = third.take()?;
    assert_eq!(growing.owner, 3);
    growing.bytes.resize(65_536, 0);
    assert!(growing.put().is_err());
    let stats = pool.stats()?;
    assert_eq!(stats.sessions_closed, 3);
    assert_eq!(stats.hot_ram_bytes, 0);
    assert_eq!(stats.cold_ssd_bytes, 0);
    Ok(())
}

#[test]
fn failed_eviction_preserves_both_the_victim_and_the_requested_page() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut config = MuxConfig4::new(dir.path().join("private"), 1);
    config.max_hot_sessions = 1;
    config.max_swap_file_bytes = 4096;
    let pool = SharedSessionPool4::new(config)?;
    let mut cold = pool.insert(Snapshot::new(1, 64))?;
    // The wire size check fails after the serializer has moved out the owner.
    let mut hot = pool.insert(Snapshot::new(2, 8192))?;
    assert!(cold.take().is_err());
    let mut kept = hot.take()?;
    assert_eq!(kept.owner, 2);
    kept.bytes.truncate(64);
    kept.put()?;
    let retrieved = cold.take()?;
    assert_eq!(retrieved.owner, 1);
    retrieved.put()?;
    assert_eq!(hot.take()?.owner, 2);
    Ok(())
}

const COUNT: usize = 512;

#[test]
fn growth_evicts_by_bytes_and_pools_never_share_pages() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut config = MuxConfig4::new(dir.path().join("private"), 1);
    config.max_hot_ram_bytes = 65_536;
    let left = SharedSessionPool4::new(config.clone())?;
    let right = SharedSessionPool4::new(config)?;
    let mut one = left.insert(Snapshot::new(1, 32_000))?;
    let mut two = right.insert(Snapshot::new(2, 32_000))?;
    assert_eq!(one.id(), two.id());
    let mut growing = left.clone().insert(Snapshot::new(3, 32_000))?;
    let _other = right.insert(Snapshot::new(4, 48_000))?;
    assert_eq!(left.stats()?.cold_sessions, 0);
    let mut active = growing.take()?;
    active.bytes.resize(48_000, 0);
    let expected = active.approx_ram_bytes();
    active.put()?;
    assert_eq!(left.stats()?.hot_ram_bytes, expected);
    assert_eq!(left.stats()?.cold_sessions, 1);
    assert_eq!(one.take()?.owner, 1);
    drop((left, growing, one));
    assert_eq!(two.take()?.owner, 2);
    Ok(())
}

fn exercise(hot: usize, bytes: usize, rounds: u8) -> anyhow::Result<Duration> {
    let dir = tempfile::tempdir()?;
    let mut config = MuxConfig4::new(dir.path().join("private"), 1);
    config.max_total_sessions = COUNT;
    config.max_hot_sessions = hot;
    config.zeroize_on_evict = true;
    let pool = SharedSessionPool4::new(config)?;
    let mut sessions = (0..COUNT)
        .map(|i| pool.insert(Snapshot::new(i, bytes)))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let start = Instant::now();
    std::thread::scope(|scope| {
        for (thread, chunk) in sessions.chunks_mut(COUNT / 4).enumerate() {
            scope.spawn(move || {
                for round in 0..rounds {
                    for (i, session) in chunk.iter_mut().enumerate() {
                        let mut active = session.take().unwrap();
                        assert_eq!(active.owner, thread * (COUNT / 4) + i);
                        assert_eq!(active.bytes[8], round);
                        active.bytes[8] += 1;
                        active.put().unwrap();
                    }
                }
            });
        }
    });
    let elapsed = start.elapsed();
    let stats = pool.stats()?;
    assert_eq!(
        stats.context_switches,
        u64::try_from(COUNT)? * u64::from(rounds)
    );
    assert_eq!(stats.hot_sessions + stats.cold_sessions, COUNT);
    assert!(stats.hot_sessions <= hot);
    assert_eq!(stats.cold_ssd_page_ins > 0, hot < COUNT);
    for (i, session) in sessions.iter_mut().enumerate() {
        let active = session.take()?;
        assert_eq!(active.owner, i);
        let mut expected = Snapshot::new(i, bytes);
        expected.bytes[8] = rounds;
        assert!(
            active.bytes == expected.bytes,
            "wrong payload for session {i}"
        );
        active.put()?;
    }
    drop(sessions);
    assert_eq!(pool.stats()?.sessions_closed, u64::try_from(COUNT)?);
    drop(pool);
    assert!(dir.path().join("private").read_dir()?.next().is_none());
    Ok(elapsed)
}

#[test]
fn four_threads_preserve_512_sessions_byte_for_byte() -> anyhow::Result<()> {
    exercise(COUNT, 128, 2)?;
    exercise(16, 128, 2)?;
    Ok(())
}

#[test]
#[ignore = "synthetic RAM versus SSD throughput, run in release with --nocapture"]
fn shared_session_throughput() -> anyhow::Result<()> {
    let rounds = 8;
    for hot in [COUNT, 16] {
        let elapsed = exercise(hot, 48 * 1024, rounds)?;
        let calls = f64::from(u32::try_from(COUNT)?) * f64::from(rounds);
        eprintln!(
            "{COUNT} sessions, 4 threads, 48 KiB, {hot} hot, {elapsed:?}, {:.0} take/put per s",
            calls / elapsed.as_secs_f64()
        );
    }
    Ok(())
}

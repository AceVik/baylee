//! Exclusive live seats over one pager. Only the pager and its accounting
//! need a lock. A caller owns its checked-out box throughout inference.

use std::fs;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use anyhow::{Context as _, ensure};

use super::{SessionResidency4, TieredSessionPool4};
use crate::{MuxConfig4, MuxMetrics4, MuxSummary4, SessionUrgency4, SnapshottableState};

#[cfg(test)]
mod tests;

// The store names files by session number. Two pools (or two processes)
// rooted at the same path must never overwrite one another's files.
struct SwapDirectory(PathBuf);

impl SwapDirectory {
    fn new(root: &Path) -> anyhow::Result<Self> {
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            builder.mode(0o700);
        }
        builder.recursive(true).create(root)?;
        ensure!(fs::symlink_metadata(root)?.is_dir(), "invalid swap root");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            ensure!(
                fs::metadata(root)?.mode() & 0o022 == 0,
                "writable swap root"
            );
        }
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).map_err(|e| anyhow::anyhow!("swap directory nonce: {e}"))?;
        let path = root
            .canonicalize()?
            .join(format!("pool-{:032x}", u128::from_le_bytes(nonce)));
        builder.recursive(false).create(&path)?;
        Ok(Self(path))
    }
}

impl Drop for SwapDirectory {
    fn drop(&mut self) {
        // Also remove any incomplete page left by a failed write.
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Shared<S: SnapshottableState> {
    pool: TieredSessionPool4<S>,
    metrics: MuxMetrics4,
    // Drop after the pool and its cold handles.
    _directory: SwapDirectory,
}

/// One shared RAM/SSD pager. Clones refer to the same sessions and quotas.
/// Hot limits count checked-out sessions at their last committed size.
/// Scratch buffers, cold metadata and in-flight growth are outside that count.
#[derive(Clone)]
pub struct SharedSessionPool4<S: SnapshottableState> {
    inner: Arc<Mutex<Shared<S>>>,
    d_model: usize,
    zeroize: bool,
}

/// Unique owner of one game. Dropping it releases its slot and any swap file.
#[must_use]
pub struct PooledSession4<S: SnapshottableState> {
    owner: SharedSessionPool4<S>,
    id: u64,
    closed: bool,
}

/// Borrowed checkout for a single activation. Call [`Self::put`] to commit.
/// Dropping it without a commit aborts this game, including during unwinding.
#[must_use]
pub struct SessionCheckout4<'a, S: SnapshottableState> {
    session: &'a mut PooledSession4<S>,
    snapshot: Option<Box<S>>,
}

impl<S: SnapshottableState> SharedSessionPool4<S> {
    /// Create a private instance directory below `config.swap_dir`.
    ///
    /// # Errors
    /// Returns configuration, randomness or swap directory failures.
    pub fn new(mut config: MuxConfig4) -> anyhow::Result<Self> {
        config.validate()?;
        let directory = SwapDirectory::new(&config.swap_dir)?;
        config.swap_dir.clone_from(&directory.0);
        let mut pool = TieredSessionPool4::new(config)?;
        pool.shared = true;
        Ok(Self {
            d_model: pool.config.d_model,
            zeroize: pool.config.zeroize_on_evict,
            inner: Arc::new(Mutex::new(Shared {
                pool,
                metrics: MuxMetrics4::default(),
                _directory: directory,
            })),
        })
    }

    fn lock(&self) -> anyhow::Result<MutexGuard<'_, Shared<S>>> {
        self.inner
            .lock()
            .map_err(|_| anyhow::anyhow!("session pager poisoned"))
    }

    /// Register a fresh game under a never-reused, pool-local ID.
    ///
    /// # Errors
    /// Returns validation, capacity or paging failures without accepting the game.
    pub fn insert(&self, mut snapshot: S) -> anyhow::Result<PooledSession4<S>> {
        snapshot.pack_fp16_in_ram();
        snapshot.validate(self.d_model)?;
        let mut state = self.lock()?;
        let Shared { pool, metrics, .. } = &mut *state;
        let id = metrics
            .sessions_created
            .checked_add(1)
            .context("session IDs exhausted")?;
        pool.insert_packed(id, snapshot, SessionUrgency4::Soon, metrics)?;
        Ok(PooledSession4 {
            owner: self.clone(),
            id,
            closed: false,
        })
    }

    /// Current residency and paging metrics. Each committed activation counts
    /// as one context switch. Percentiles are calculated outside the lock.
    ///
    /// # Errors
    /// Returns an error if another thread panicked inside the pager.
    pub fn stats(&self) -> anyhow::Result<MuxSummary4> {
        let state = self.lock()?;
        let pool = &state.pool;
        let slots = pool.config.worker_slots;
        let hot = pool.hot_count();
        let cold = pool.cold_count();
        let ram = pool.hot_ram_bytes();
        let disk = pool.cold_ssd_bytes();
        let metrics = state.metrics.clone();
        drop(state);
        Ok(metrics.summarize(slots, hot, cold, ram, disk))
    }
}

impl<S: SnapshottableState> PooledSession4<S> {
    /// Stable within the pool for the lifetime of the game.
    #[must_use]
    pub const fn id(&self) -> u64 {
        self.id
    }

    /// Activate this game's snapshot without holding a lock during inference.
    ///
    /// # Errors
    /// Returns an error for an aborted game, failed page-in or exhausted hot
    /// quota. A failed page-in leaves the original cold record available.
    pub fn take(&mut self) -> anyhow::Result<SessionCheckout4<'_, S>> {
        ensure!(!self.closed, "session {} was aborted", self.id);
        let snapshot = {
            let mut state = self.owner.lock()?;
            let Shared { pool, metrics, .. } = &mut *state;
            pool.checkout_hot_box(self.id, metrics)?.0
        };
        Ok(SessionCheckout4 {
            session: self,
            snapshot: Some(snapshot),
        })
    }

    fn close(&mut self) {
        if !self.closed {
            self.closed = true;
            // Even after a panic, release only our own record. Normal
            // operations still propagate the poison error to the caller.
            let mut state = self
                .owner
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Shared { pool, metrics, .. } = &mut *state;
            pool.remove_session(self.id, metrics);
        }
    }
}

impl<S: SnapshottableState> Drop for PooledSession4<S> {
    fn drop(&mut self) {
        self.close();
    }
}

impl<S: SnapshottableState> Deref for SessionCheckout4<'_, S> {
    type Target = S;

    fn deref(&self) -> &S {
        self.snapshot.as_deref().expect("active checkout")
    }
}

impl<S: SnapshottableState> DerefMut for SessionCheckout4<'_, S> {
    fn deref_mut(&mut self) -> &mut S {
        self.snapshot.as_deref_mut().expect("active checkout")
    }
}

impl<S: SnapshottableState> SessionCheckout4<'_, S> {
    /// Return the updated snapshot to its original game.
    ///
    /// # Errors
    /// Validation, capacity or paging failures explicitly abort the game.
    /// An earlier revision is never served in place of a failed update.
    pub fn put(mut self) -> anyhow::Result<()> {
        self.commit().context("session update failed, game aborted")
    }

    fn commit(&mut self) -> anyhow::Result<()> {
        self.pack_fp16_in_ram();
        self.validate(self.session.owner.d_model)?;
        let bytes = self.approx_ram_bytes();
        let id = self.session.id;
        let mut state = self.session.owner.lock()?;
        let Shared { pool, metrics, .. } = &mut *state;
        let Some(SessionResidency4::CheckedOut { prev_ram_bytes }) =
            pool.sessions.get(&id).map(|rec| &rec.residency)
        else {
            anyhow::bail!("session {id} is not checked out");
        };
        // The checkout already reserves a slot and its previous byte count.
        // Do all fallible paging before moving the box back into the pool.
        ensure!(
            bytes <= pool.config.max_hot_ram_bytes,
            "updated snapshot exceeds the Hot RAM byte limit"
        );
        let growth = bytes.saturating_sub(*prev_ram_bytes);
        pool.evict_until_fits(&[id], growth, false, metrics)?;
        let snapshot = self
            .snapshot
            .take()
            .context("missing checked-out snapshot")?;
        pool.commit_hot_box(id, snapshot, SessionUrgency4::Soon, metrics)?;
        metrics.context_switches += 1;
        Ok(())
    }
}

impl<S: SnapshottableState> Drop for SessionCheckout4<'_, S> {
    fn drop(&mut self) {
        if let Some(snapshot) = &mut self.snapshot {
            self.session.close();
            if self.session.owner.zeroize {
                snapshot.zeroize_sensitive();
            }
        }
    }
}

//! Bound one-use seat invitations until the client demonstrates receipt of its new bearer.
use std::{
    future::pending,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tokio::time::{Instant, sleep_until};

/// An invitation must be spent and its resulting credential used within this time.
pub const ENROLLMENT_WINDOW: Duration = Duration::from_mins(2);

/// Tracks the first authenticated seat call independently at each admission boundary.
pub struct EnrollmentWindow {
    deadline: Instant,
    confirmed: AtomicBool,
}

impl EnrollmentWindow {
    /// Start the window with the grant, bounded by its lifetime.
    pub fn new(start: Instant, until: Instant) -> Self {
        Self {
            deadline: until.min(start + ENROLLMENT_WINDOW),
            confirmed: AtomicBool::new(false),
        }
    }

    /// Time left to enroll and present the resulting bearer.
    pub fn remaining(&self, now: Instant) -> Duration {
        self.deadline.saturating_duration_since(now)
    }

    /// Record receipt only after validating the issued bearer. The caller separately checks grant expiry.
    pub fn confirm(&self, now: Instant) -> bool {
        if self.confirmed.load(Ordering::Relaxed) {
            return true;
        }
        if now >= self.deadline {
            return false;
        }
        self.confirmed.store(true, Ordering::Relaxed);
        true
    }

    /// Return at the window boundary if an enrolled client has never proved receipt.
    pub async fn unused(&self) {
        sleep_until(self.deadline).await;
        if self.confirmed.load(Ordering::Relaxed) {
            pending::<()>().await;
        }
    }
}

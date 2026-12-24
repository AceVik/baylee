//! Whether others may join parties on this computer, for a switch in the settings.

use crate::worker;
use std::thread::JoinHandle;

/// Our rule in Windows' firewall. A screen makes one when it opens, draws [`Self::state`]
/// and calls [`Self::poll`] once a frame. Nothing here waits.
#[derive(Debug)]
pub struct Permission {
    state: Permitted,
    work: Option<JoinHandle<bool>>,
}

/// How it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permitted {
    /// This system asks for itself, or not at all: there is no switch to show.
    NoSwitch,
    /// Not known yet.
    Looking,
    /// Windows lets others in to a party. [`Permission::forget`] ends that.
    Yes,
    /// It does not. Opening a party asks for it.
    No,
    /// Windows asks whether the rule may go, perhaps behind the game.
    Asking,
}

impl Permission {
    /// Whether this system asks, so that there is a switch to show.
    pub const HERE: bool = worker::ASKS;

    /// One that stands like this and asks nobody, for a screen's test.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub const fn shown(state: Permitted) -> Self {
        Self { state, work: None }
    }

    /// Looks how it stands.
    #[must_use]
    pub fn look() -> Self {
        Self::of(worker::rule(false))
    }

    pub(crate) fn of(work: Option<JoinHandle<bool>>) -> Self {
        let state = match work {
            Some(_) => Permitted::Looking,
            None => Permitted::NoSwitch,
        };
        Self { state, work }
    }

    /// Takes the rule away. Windows asks once; after a no it is still [`Permitted::Yes`].
    pub fn forget(&mut self) {
        if self.state == Permitted::Yes {
            self.ask(worker::rule(true));
        }
    }

    pub(crate) fn ask(&mut self, work: Option<JoinHandle<bool>>) {
        if work.is_some() {
            self.state = Permitted::Asking;
            self.work = work;
        }
    }

    /// Takes what is new. Whether the state changed.
    pub fn poll(&mut self) -> bool {
        let Some(work) = self.work.take_if(|work| work.is_finished()) else {
            return false;
        };
        self.state = match work.join() {
            Ok(false) => Permitted::No,
            // Better a switch that does nothing than a rule nobody hears of.
            Ok(true) | Err(_) => Permitted::Yes,
        };
        true
    }

    /// How it stands.
    #[must_use]
    pub const fn state(&self) -> Permitted {
        self.state
    }
}

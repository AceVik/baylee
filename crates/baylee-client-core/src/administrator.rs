//! What the client holds for an administrator who follows a game unseen
//! (`docs/protocol/watching.md` §"What the administrator sees"): the hidden
//! cards, the switch back to what a spectator sees, and where the hands
//! stand.
//!
//! Nothing here is put into the [`PlayerView`](baylee_view::PlayerView) the
//! table is drawn from. Whatever draws a hidden card asks [`Administrator`]
//! for it, so with the switch thrown, or without an administrator, there is
//! nothing to draw.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use baylee_core::ids::{ObjectId, PlayerId, PrintRef};
use baylee_view::{AdministratorView, GameStatic, HiddenCard, PrintEntry};

mod dock;

pub use dock::{Cell, Dock, FAN_GAP};

/// Why a followed game shows its administrator what a spectator sees and no more.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Withheld {
    /// The gateway's operator has not switched the hidden cards on.
    SwitchedOff,
    /// The game sends none this client can read: its engine is of before they
    /// were sent, or of another layout.
    OtherVersion,
}

/// What the followed game's socket brought.
#[derive(Clone)]
pub enum Told {
    /// The hidden cards as they stand now.
    Cards {
        /// Every one of them.
        view: Arc<AdministratorView>,
        /// The printings they are drawn from, where any came since last time.
        prints: Option<BTreeMap<PrintRef, PrintEntry>>,
    },
    /// None will come, and why.
    Unavailable(Withheld),
    /// The socket is closed for good, and what it brought goes with it.
    Over,
}

impl fmt::Debug for Told {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Cards { .. } => "Told::Cards(..)",
            Self::Unavailable(_) => "Told::Unavailable(..)",
            Self::Over => "Told::Over",
        })
    }
}

/// An administrator at a table nobody there knows them to be at.
#[derive(Clone, Default)]
pub struct Administrator {
    view: Option<Arc<AdministratorView>>,
    prints: BTreeMap<PrintRef, PrintEntry>,
    unavailable: Option<Withheld>,
    as_spectator: bool,
    /// The reader's clock, in seconds, when `view` came.
    heard_at: f64,
    /// Moves whenever what may be drawn does.
    revision: u64,
}

impl fmt::Debug for Administrator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Administrator")
            .field("cards", &self.view.is_some())
            .field("unavailable", &self.unavailable)
            .field("as_spectator", &self.as_spectator)
            .finish_non_exhaustive()
    }
}

impl Administrator {
    /// Takes in what the socket brought at `now`, the reader's clock in
    /// seconds.
    pub fn hear(&mut self, told: Told, now: f64) {
        self.revision += 1;
        match told {
            Told::Cards { view, prints } => {
                self.view = Some(view);
                if let Some(prints) = prints {
                    self.prints = prints;
                }
                self.unavailable = None;
                self.heard_at = now;
            }
            Told::Unavailable(why) => {
                self.forget();
                self.unavailable = Some(why);
            }
            Told::Over => self.forget(),
        }
    }

    fn forget(&mut self) {
        self.view = None;
        self.prints.clear();
    }

    /// The hidden cards, unless the administrator looks at the table as a
    /// spectator does or none have come.
    #[must_use]
    pub const fn shown(&self) -> Option<&Arc<AdministratorView>> {
        if self.as_spectator {
            None
        } else {
            self.view.as_ref()
        }
    }

    /// Why this game shows its administrators no more than a spectator, if it
    /// does not.
    #[must_use]
    pub const fn unavailable(&self) -> Option<Withheld> {
        self.unavailable
    }

    /// Whether the switch is thrown: the table as a spectator sees it.
    #[must_use]
    pub const fn as_spectator(&self) -> bool {
        self.as_spectator
    }

    /// Throws the switch. It is this client's own; nobody is told.
    pub const fn switch(&mut self) {
        self.as_spectator = !self.as_spectator;
        self.revision += 1;
    }

    /// Whether there is something the switch hides.
    #[must_use]
    pub const fn has_cards(&self) -> bool {
        self.view.is_some()
    }

    /// A number that moves whenever [`Self::shown`] may answer otherwise, for
    /// whoever draws from it.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// The hidden card `id`, wherever it is.
    #[must_use]
    pub fn card(&self, id: ObjectId) -> Option<&HiddenCard> {
        self.shown()?.cards().find(|card| card.id == id)
    }

    /// What the blank `id` on the table really is.
    #[must_use]
    pub fn face_down(&self, id: ObjectId) -> Option<&HiddenCard> {
        self.shown()?.face_down(id)
    }

    /// How long `player` has been asked, in whole seconds, at `now` on the
    /// clock [`Self::hear`] was given. `None` for a seat nobody asks.
    #[must_use]
    pub fn asked_for(&self, player: PlayerId, now: f64) -> Option<u64> {
        let asked = self.shown()?.asked.iter().find(|a| a.player == player)?;
        let since = std::time::Duration::from_secs_f64((now - self.heard_at).max(0.0));
        Some((std::time::Duration::from_millis(asked.waited_ms) + since).as_secs())
    }

    /// Fills the holes of the public print table with the printings of the
    /// hidden cards, in this client's own copy of it, so that their pictures
    /// can be looked up like any other. Answers whether it filled one.
    pub fn lend_prints(&self, statics: &mut GameStatic) -> bool {
        let mut lent = false;
        for (print, entry) in &self.prints {
            let at = usize::from(print.get());
            if statics.prints.len() <= at {
                statics.prints.resize(at + 1, None);
            }
            if statics.prints[at].is_none() {
                statics.prints[at] = Some(entry.clone());
                lent = true;
            }
        }
        lent
    }

    /// Whether `print` came with the hidden cards. Such a picture is fetched
    /// when it is drawn and not ahead of time: a library is a hundred of them.
    #[must_use]
    pub fn lent(&self, print: PrintRef) -> bool {
        self.prints.contains_key(&print)
    }
}

/// How long a seat has been asked, as a clock: "0:07", "12:30".
#[must_use]
pub fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests;

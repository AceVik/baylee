//! One seat's stream of views: a snapshot, then what changed.
//!
//! A host keeps a [`ViewSender`] per seat and whoever reads the seat keeps a
//! [`ViewReader`]; everything between them is bytes, and everything above them
//! holds a whole [`PlayerView`]. The rule the two keep between them is short: a
//! reader that cannot place a frame holds the view it had and asks for a
//! snapshot, once, and until one arrives it passes over what comes. A gap, a
//! wrong digest and bytes that do not read all end there, so nothing a socket
//! delivers can leave a reader on a wrong table or take it down.

use serde::{Deserialize, Serialize};

use super::{PatchError, ViewPatch, apply, diff};
use crate::player_view::PlayerView;
use crate::seats::with_legacy_mana;
use baylee_core::ids::PlayerId;
use baylee_core::wire::{self, Unreadable};

/// What a frame's view bytes hold.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(from = "Received")]
pub enum ViewFrame {
    /// The whole view: on joining, on coming back, and when a reader asks.
    Snapshot(Box<PlayerView>),
    /// What changed since the view the reader holds.
    Patch(Box<ViewPatch>),
}

/// [`ViewFrame`] as it is written, so that a host need not own what it sends.
/// The variants and their order are [`Received`]'s.
#[derive(Serialize)]
enum Written<'a> {
    Snapshot(&'a PlayerView),
    Patch(&'a ViewPatch),
    Table(
        &'a PlayerView,
        crate::TableFacts,
        Option<baylee_core::preset::Role>,
    ),
}

#[derive(Deserialize)]
enum Received {
    Snapshot(Box<PlayerView>),
    Patch(Box<ViewPatch>),
    Table(
        Box<PlayerView>,
        crate::TableFacts,
        Option<baylee_core::preset::Role>,
    ),
}

impl From<Received> for ViewFrame {
    fn from(value: Received) -> Self {
        match value {
            Received::Snapshot(view) => Self::Snapshot(view),
            Received::Patch(patch) => Self::Patch(patch),
            Received::Table(mut view, table, role) => {
                view.table = Some(table);
                view.my_role = role;
                Self::Snapshot(view)
            }
        }
    }
}

impl Serialize for ViewFrame {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Snapshot(view) => Written::whole(view),
            Self::Patch(patch) => Written::Patch(patch),
        }
        .serialize(serializer)
    }
}

impl<'a> Written<'a> {
    fn whole(view: &'a PlayerView) -> Self {
        match view.table {
            Some(table) => Self::Table(view, table, view.my_role),
            None => Self::Snapshot(view),
        }
    }

    fn encode(&self) -> Vec<u8> {
        wire::encode(self)
    }
}

impl ViewFrame {
    /// Write a complete seat snapshot directly into a worker message.
    /// A positional `PlayerView` alone omits the table and private role.
    ///
    /// # Errors
    /// The enclosing message cannot be written.
    pub fn serialize_snapshot<S: serde::Serializer>(
        view: &PlayerView,
        out: S,
    ) -> Result<S::Ok, S::Error> {
        Written::whole(view).serialize(out)
    }

    /// Read the complete view a worker routed to this seat.
    ///
    /// # Errors
    /// The message is malformed or contains a patch without its base.
    pub fn deserialize_snapshot<'de, D: serde::Deserializer<'de>>(
        input: D,
    ) -> Result<Box<PlayerView>, D::Error> {
        match Self::deserialize(input)? {
            Self::Snapshot(view) => Ok(view),
            Self::Patch(_) => Err(serde::de::Error::custom("expected a full seat snapshot")),
        }
    }

    /// Reads a frame's view bytes.
    ///
    /// # Errors
    /// When they are not a view frame.
    pub fn decode(bytes: &[u8]) -> Result<Self, Unreadable> {
        wire::decode(bytes)
    }

    /// Whose view this is.
    #[must_use]
    pub fn seat(&self) -> PlayerId {
        match self {
            Self::Snapshot(view) => view.seat,
            Self::Patch(patch) => patch.seat,
        }
    }

    /// `view` whole, as a frame's bytes: for what is told once and keeps no
    /// stream, such as a replay's moment.
    #[must_use]
    pub fn snapshot_of(view: &PlayerView) -> Vec<u8> {
        Written::whole(view).encode()
    }

    /// The whole view these bytes hold; `None` for anything else.
    #[must_use]
    pub fn whole(bytes: &[u8]) -> Option<PlayerView> {
        match Self::decode(bytes).or_else(|_| with_legacy_mana(|| Self::decode(bytes))) {
            Ok(Self::Snapshot(view)) => Some(*view),
            _ => None,
        }
    }
}

/// What a host remembers of one seat: the last view it told it. One seat's and
/// no other's, because a patch is that seat's cards ([`super`], "Hidden
/// information"): it refuses to patch across seats and goes whole instead.
#[derive(Clone, Debug, Default)]
pub struct ViewSender {
    last: Option<Box<PlayerView>>,
    /// Every frame goes whole ([`Self::tell_whole`]).
    whole: bool,
}

impl ViewSender {
    /// From here on every frame carries the whole view: for what keeps no
    /// stream, a replay whose moments are read in any order.
    pub const fn tell_whole(&mut self) {
        self.whole = true;
    }

    /// The frame that tells the seat `view`: a patch on what it was last told,
    /// or the whole view when it holds none.
    ///
    /// A debug build proves every patch, whole or not, by applying it and
    /// comparing what it left with `view`.
    pub fn next(&mut self, view: &PlayerView) -> Vec<u8> {
        let patch = self
            .last
            .as_ref()
            .filter(|last| last.seat == view.seat && (cfg!(debug_assertions) || !self.whole))
            .map(|last| {
                let patch = diff(last, view);
                debug_assert_eq!(
                    apply(last, &patch).as_ref(),
                    Ok(view),
                    "a patch leaves its view"
                );
                patch
            });
        let frame = match patch.filter(|_| !self.whole) {
            Some(patch) => Written::Patch(&patch).encode(),
            None => Written::whole(view).encode(),
        };
        self.last = Some(Box::new(view.clone()));
        frame
    }

    /// The frame that tells the seat `view` whole, whatever it holds.
    pub fn snapshot(&mut self, view: &PlayerView) -> Vec<u8> {
        self.last = Some(Box::new(view.clone()));
        Written::whole(view).encode()
    }

    /// The view the seat was last told: what its next patch is a patch on.
    #[must_use]
    pub fn last(&self) -> Option<&PlayerView> {
        self.last.as_deref()
    }

    /// The seat holds nothing any more: a new socket. Its next frame is whole.
    pub fn forget(&mut self) {
        self.last = None;
    }
}

/// Why a [`ViewReader`] holds no current view: it has to ask for a snapshot.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ViewLost {
    /// The bytes did not read.
    Unreadable(Unreadable),
    /// A patch came with no view to apply it to.
    NoBase,
    /// A patch did not apply.
    Patch(PatchError),
}

impl std::fmt::Display for ViewLost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable(why) => why.fmt(f),
            Self::NoBase => f.write_str("a patch came before any view"),
            Self::Patch(why) => why.fmt(f),
        }
    }
}

impl std::error::Error for ViewLost {}

/// What a reader of one seat holds: the view its frames left.
#[derive(Clone, Debug, Default)]
pub struct ViewReader {
    view: Option<PlayerView>,
    /// A snapshot has been asked for and has not come.
    waiting: bool,
    // Established by the first snapshot. A patch must use its base's layout.
    legacy_mana: Option<bool>,
}

impl ViewReader {
    /// Reads a frame's view bytes, and says what the seat's view is now.
    ///
    /// `Ok(Some)` is the view after this frame. Empty bytes change nothing: a
    /// frame that carries more of a long log and no view. `Ok(None)` is a patch
    /// passed over while a snapshot is on its way, and the view held stays.
    ///
    /// # Errors
    /// [`ViewLost`]: the caller asks for a snapshot, once. Until one arrives
    /// this answers `Ok(None)`, so a burst of patches costs one question.
    pub fn read(&mut self, bytes: &[u8]) -> Result<Option<&PlayerView>, ViewLost> {
        if bytes.is_empty() {
            return Ok(self.view.as_ref());
        }
        let decoded = if self.legacy_mana == Some(true) {
            with_legacy_mana(|| ViewFrame::decode(bytes))
        } else {
            ViewFrame::decode(bytes).or_else(|why| {
                if self.legacy_mana.is_none()
                    && let Ok(frame @ ViewFrame::Snapshot(_)) =
                        with_legacy_mana(|| ViewFrame::decode(bytes))
                {
                    self.legacy_mana = Some(true);
                    return Ok(frame);
                }
                Err(why)
            })
        };
        let frame = match decoded {
            Ok(frame) => frame,
            Err(why) => return self.lost(ViewLost::Unreadable(why)),
        };
        match frame {
            ViewFrame::Snapshot(view) => {
                self.legacy_mana.get_or_insert(false);
                self.waiting = false;
                self.view = Some(*view);
            }
            ViewFrame::Patch(_) if self.waiting => return Ok(None),
            ViewFrame::Patch(patch) => {
                let Some(held) = &self.view else {
                    return self.lost(ViewLost::NoBase);
                };
                let applied = if self.legacy_mana == Some(true) {
                    with_legacy_mana(|| apply(held, &patch))
                } else {
                    apply(held, &patch)
                };
                match applied {
                    Ok(view) => self.view = Some(view),
                    Err(why) => return self.lost(ViewLost::Patch(why)),
                }
            }
        }
        Ok(self.view.as_ref())
    }

    /// The view the last frame left.
    #[must_use]
    pub const fn view(&self) -> Option<&PlayerView> {
        self.view.as_ref()
    }

    /// Whether a frame was lost and the reader is waiting for a fresh snapshot.
    #[must_use]
    pub const fn is_waiting(&self) -> bool {
        self.waiting
    }

    fn lost(&mut self, why: ViewLost) -> Result<Option<&PlayerView>, ViewLost> {
        if self.waiting {
            return Ok(None);
        }
        self.waiting = true;
        Err(why)
    }
}

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;

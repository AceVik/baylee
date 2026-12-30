//! The administrators' stream: everything once, then the piles that changed.
//!
//! A pile goes whole when it changes. A library changes when a card is drawn
//! from it, which is once a turn, and a frame that says nothing new is not
//! sent, so this costs a few kilobytes a turn for the few who watch.

use super::{AdministratorView, AskedSeat, HiddenCard, HiddenSeat};
use crate::game_static::PrintEntry;
use baylee_core::ids::{PlayerId, PrintRef};
use baylee_core::preset::Role;
use baylee_core::wire::{self, Unreadable};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Which of a seat's piles a [`Pile`] is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum Which {
    Hand,
    Library,
    Sideboard,
}

/// One pile as it stands now.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Pile {
    player: PlayerId,
    which: Which,
    cards: Vec<HiddenCard>,
}

/// One frame of the stream: what changed since the one before it.
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AdministratorFrame {
    /// The frame's place in the stream. Nought begins it anew: what a reader
    /// held before is gone, and every pile is in the frame.
    number: u32,
    /// Which view of the table this belongs to.
    seq: u64,
    /// The seats and their cards in order. Empty on an unchanged deal.
    seats: Vec<(PlayerId, Option<Role>)>,
    piles: Vec<Pile>,
    face_down: Option<Vec<HiddenCard>>,
    asked: Vec<AskedSeat>,
    /// The printings of these cards not sent before, by their `PrintRef`. The
    /// public print table holds only what was shown in public, so it cannot
    /// serve here, and these must not go into it.
    prints: Vec<(PrintRef, PrintEntry)>,
}

impl fmt::Debug for AdministratorFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdministratorFrame")
            .field("number", &self.number)
            .field("seq", &self.seq)
            .field("piles", &self.piles.len())
            .field("prints", &self.prints.len())
            .finish_non_exhaustive()
    }
}

/// What a host remembers of the administrators' stream of one game. All of
/// them are told the same, so there is one.
#[derive(Clone, Default)]
pub struct AdministratorSender {
    last: Option<AdministratorView>,
    /// Who was being asked, and which question it was, by the host's count.
    asked: Vec<(PlayerId, u64)>,
    next: u32,
    prints: BTreeSet<PrintRef>,
}

impl fmt::Debug for AdministratorSender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdministratorSender")
            .field("next", &self.next)
            .finish_non_exhaustive()
    }
}

impl AdministratorSender {
    /// Begins the stream anew with the next frame: somebody arrived, or fell
    /// behind.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    /// The frame that tells `view`, or `None` when it says nothing new.
    ///
    /// `asked` names the questions behind [`AdministratorView::asked`]: how long
    /// a seat has been waited for grows by itself and is not news, a new
    /// question is. `print` answers for a printing not sent before.
    pub fn next(
        &mut self,
        view: AdministratorView,
        asked: Vec<(PlayerId, u64)>,
        print: impl Fn(PrintRef) -> Option<PrintEntry>,
    ) -> Option<Vec<u8>> {
        let last = self.last.take();
        let mut frame = AdministratorFrame {
            number: self.next,
            seq: view.seq,
            asked: view.asked.clone(),
            ..AdministratorFrame::default()
        };
        let identity = |seat: &HiddenSeat| (seat.player, seat.role);
        let order: Vec<_> = view.seats.iter().map(identity).collect();
        if last
            .as_ref()
            .is_none_or(|last| !last.seats.iter().map(identity).eq(order.iter().copied()))
        {
            frame.seats = order;
        }
        for seat in &view.seats {
            let held = last.as_ref().and_then(|last| last.seat(seat.player));
            for (which, cards, held) in [
                (Which::Hand, &seat.hand, held.map(|h| &h.hand)),
                (Which::Library, &seat.library, held.map(|h| &h.library)),
                (
                    Which::Sideboard,
                    &seat.sideboard,
                    held.map(|h| &h.sideboard),
                ),
            ] {
                if held != Some(cards) && (held.is_some() || !cards.is_empty()) {
                    frame.piles.push(Pile {
                        player: seat.player,
                        which,
                        cards: cards.clone(),
                    });
                }
            }
        }
        if last.as_ref().map(|last| &last.face_down) != Some(&view.face_down) {
            frame.face_down = Some(view.face_down.clone());
        }
        for at in view.prints() {
            if self.prints.insert(at)
                && let Some(entry) = print(at)
            {
                frame.prints.push((at, entry));
            }
        }
        let news = last.is_none()
            || self.asked != asked
            || !frame.seats.is_empty()
            || !frame.piles.is_empty()
            || frame.face_down.is_some();
        self.last = Some(view);
        if !news {
            return None;
        }
        self.asked = asked;
        // Nought begins a stream, so a count that ran out does not come to it.
        self.next = self.next.checked_add(1).unwrap_or(1);
        Some(wire::encode(&frame))
    }
}

/// Why a reader holds nothing current: it has to ask for everything again.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AdministratorLost {
    /// A layout this build does not read ([`super::ADMINISTRATOR_VERSION`]).
    Layout(u32),
    /// The bytes did not read.
    Unreadable(Unreadable),
    /// A frame did not come.
    Gap,
}

impl fmt::Display for AdministratorLost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Layout(told) => write!(f, "the administrators' table has layout {told}"),
            Self::Unreadable(why) => why.fmt(f),
            Self::Gap => f.write_str("a frame of the administrators' table is missing"),
        }
    }
}

impl std::error::Error for AdministratorLost {}

/// What an administrator's frames leave them.
#[derive(Clone, Default)]
pub struct AdministratorReader {
    view: Option<AdministratorView>,
    next: u32,
    /// A map and not a list, so that no host can make it grow without end.
    prints: BTreeMap<PrintRef, PrintEntry>,
}

impl fmt::Debug for AdministratorReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdministratorReader")
            .field("view", &self.view)
            .finish_non_exhaustive()
    }
}

impl AdministratorReader {
    /// Reads one frame of `layout` and says what is known now. `Ok(None)` is a
    /// frame passed over: it belongs to a stream that ran before this reader.
    ///
    /// # Errors
    /// [`AdministratorLost`], once: from then on frames are passed over until
    /// the stream begins anew.
    pub fn read(
        &mut self,
        layout: u32,
        bytes: &[u8],
    ) -> Result<Option<&AdministratorView>, AdministratorLost> {
        if layout != super::ADMINISTRATOR_VERSION {
            self.forget();
            return Err(AdministratorLost::Layout(layout));
        }
        let frame: AdministratorFrame = wire::decode(bytes).map_err(|why| {
            self.forget();
            AdministratorLost::Unreadable(why)
        })?;
        let mut view = if frame.number == 0 {
            self.prints.clear();
            AdministratorView::default()
        } else {
            let Some(view) = self.view.take() else {
                return Ok(None);
            };
            if frame.number != self.next {
                self.forget();
                return Err(AdministratorLost::Gap);
            }
            view
        };
        self.next = frame.number.checked_add(1).unwrap_or(1);
        view.seq = frame.seq;
        if !frame.seats.is_empty() {
            let mut held = std::mem::take(&mut view.seats);
            view.seats = frame
                .seats
                .into_iter()
                .map(|(player, role)| {
                    held.iter()
                        .position(|seat| seat.player == player)
                        .map_or_else(
                            || HiddenSeat {
                                player,
                                role,
                                hand: Vec::new(),
                                library: Vec::new(),
                                sideboard: Vec::new(),
                            },
                            |at| HiddenSeat {
                                role,
                                ..held.swap_remove(at)
                            },
                        )
                })
                .collect();
        }
        for pile in frame.piles {
            if let Some(seat) = view.seats.iter_mut().find(|s| s.player == pile.player) {
                *match pile.which {
                    Which::Hand => &mut seat.hand,
                    Which::Library => &mut seat.library,
                    Which::Sideboard => &mut seat.sideboard,
                } = pile.cards;
            }
        }
        if let Some(face_down) = frame.face_down {
            view.face_down = face_down;
        }
        view.asked = frame.asked;
        self.prints.extend(frame.prints);
        Ok(Some(self.view.insert(view)))
    }

    /// What is known now.
    #[must_use]
    pub const fn view(&self) -> Option<&AdministratorView> {
        self.view.as_ref()
    }

    /// The printings these cards are drawn from, by their `PrintRef`.
    #[must_use]
    pub const fn prints(&self) -> &BTreeMap<PrintRef, PrintEntry> {
        &self.prints
    }

    /// Lets go of everything: a socket that closed, or a frame that did not
    /// fit.
    pub fn forget(&mut self) {
        *self = Self::default();
    }
}

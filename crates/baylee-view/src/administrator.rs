//! What an administrator who follows a game unseen is shown beside the public
//! table (`docs/protocol/watching.md` §"What the administrator sees").
//!
//! It is the one thing in this crate that names a hidden card, and it is a type
//! of its own so that nothing else can: [`PlayerView`] and [`SpectatorView`]
//! have no field for any of it, nothing here turns into either of them, and it
//! travels in an envelope of its own (`AdministratorTable`) that no seat and no
//! spectator is sent. Its `Debug` counts the cards and names none, so a line in
//! a log cannot either.
//!
//! What it holds is what the public table leaves out and no more: the board,
//! the counts and the log come to an administrator in the spectators' frames.
//!
//! [`PlayerView`]: crate::PlayerView
//! [`SpectatorView`]: crate::SpectatorView

mod stream;

pub use stream::{AdministratorFrame, AdministratorLost, AdministratorReader, AdministratorSender};

use crate::SharedName;
use crate::objects::CardIdentity;
use baylee_core::color::ColorSet;
use baylee_core::ids::{ObjectId, PlayerId, PrintRef};
use baylee_core::types::TypeSet;
use serde::{Deserialize, Serialize};
use std::fmt;

/// The layout of [`AdministratorFrame`] on the wire. A game keeps the engine it
/// began on, so a client may meet an older one: it reads this layout and no
/// other. Raise it with every change to a type in this module or to one they
/// hold (`the_layout_is_what_its_number_says`).
pub const ADMINISTRATOR_VERSION: u32 = 2;

/// A card the public table does not name: what it really is, whichever way it
/// lies.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiddenCard {
    /// Engine object handle, the one the public table names it by where it
    /// shows it as a blank.
    pub id: ObjectId,
    /// The card; `None` for a token that lies face down.
    pub card: Option<CardIdentity>,
    /// The token it is, where it is one.
    pub token: Option<u16>,
    /// Its printed name.
    pub name: SharedName,
    /// Its mana value.
    pub mana_value: u32,
    /// Its colours.
    pub colors: ColorSet,
    /// Its card types.
    pub types: TypeSet,
    /// Whether it is one of a seat's commanders.
    pub commander: bool,
}

impl fmt::Debug for HiddenCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HiddenCard(..)")
    }
}

/// A seat's cards nobody but its player may see, or not even they.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiddenSeat {
    /// Whose.
    pub player: PlayerId,
    /// The dealt card, including a face-down role. Never printed by Debug.
    pub role: Option<baylee_core::preset::Role>,
    /// The hand, in its player's order.
    pub hand: Vec<HiddenCard>,
    /// The library in its order: the first is the top card, the next one drawn.
    pub library: Vec<HiddenCard>,
    /// What lies outside the game for this player: their sideboard.
    pub sideboard: Vec<HiddenCard>,
}

impl fmt::Debug for HiddenSeat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HiddenSeat")
            .field("player", &self.player)
            .field("hand", &self.hand.len())
            .field("library", &self.library.len())
            .field("sideboard", &self.sideboard.len())
            .finish_non_exhaustive()
    }
}

/// A seat that owes an answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct AskedSeat {
    /// Whom the table waits for.
    pub player: PlayerId,
    /// How long it had been waiting, in milliseconds, when this was sent.
    pub waited_ms: u64,
}

/// Everything the public table leaves out.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct AdministratorView {
    /// Which view of the table this belongs to (`SpectatorView::seq`).
    pub seq: u64,
    /// Every seat, in seat order.
    pub seats: Vec<HiddenSeat>,
    /// What lies face down on the battlefield, on the stack and in exile, by
    /// the handle the public table draws its blank under.
    pub face_down: Vec<HiddenCard>,
    /// Who is being asked now. Several at once only while the opening hands are
    /// decided.
    pub asked: Vec<AskedSeat>,
}

impl fmt::Debug for AdministratorView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdministratorView")
            .field("seq", &self.seq)
            .field("seats", &self.seats)
            .field("face_down", &self.face_down.len())
            .field("asked", &self.asked)
            .finish()
    }
}

impl AdministratorView {
    /// `player`'s hidden cards.
    #[must_use]
    pub fn seat(&self, player: PlayerId) -> Option<&HiddenSeat> {
        self.seats.iter().find(|seat| seat.player == player)
    }

    /// What the blank `id` on the public table really is.
    #[must_use]
    pub fn face_down(&self, id: ObjectId) -> Option<&HiddenCard> {
        self.face_down.iter().find(|card| card.id == id)
    }

    /// Every hidden card, wherever it is.
    pub fn cards(&self) -> impl Iterator<Item = &HiddenCard> {
        self.seats
            .iter()
            .flat_map(|seat| [&seat.hand, &seat.library, &seat.sideboard])
            .flatten()
            .chain(&self.face_down)
    }

    /// Every printing these cards are drawn from.
    pub fn prints(&self) -> impl Iterator<Item = PrintRef> + '_ {
        self.cards().filter_map(|card| card.card).map(|c| c.print)
    }
}

#[cfg(test)]
mod tests;

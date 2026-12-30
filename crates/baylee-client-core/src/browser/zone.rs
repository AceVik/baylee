//! The zones the panel lists: which there are, what they are called, and
//! what lies in one.

use super::{Browser, Interaction, PlayerView, PublicObject};
use crate::i18n::Phrase;
use baylee_core::ids::PlayerId;

/// A zone the browser can show.
///
/// Ordered as the tabs are: what the engine is showing first, because a
/// choice that opens the tray is nearly always about those cards. `Ord` is
/// that same tab order and the sort relies on it: whatever the rows are sorted
/// by, they stay grouped by zone, because the tabs are the panel's first
/// structure and a list that interleaved a graveyard with an exile would have
/// thrown it away.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum BrowseZone {
    /// Cards the engine is showing this seat — a search, a scry, a reveal.
    /// They belong to no zone the seat can otherwise see.
    Looking,
    /// Offered permanents obscured by a mixed-zone card-choice dialog.
    Battlefield,
    /// The stack. Listed because a spell or ability can be a target, and
    /// because a player wants to read what is about to resolve.
    Stack,
    /// A seat's graveyard.
    Graveyard(PlayerId),
    /// A seat's public exile.
    Exile(PlayerId),
    /// A seat's command zone.
    Command(PlayerId),
    /// Another seat's hand, visible by a game rule or teammate sharing.
    ShownHand(PlayerId),
    /// The top card of a seat's library, while this seat may see it.
    KnownTop(PlayerId),
    /// A seat's library in its order, which only an administrator who follows
    /// the game unseen is shown ([`Browser::show_hidden`]).
    Library(PlayerId),
    /// A seat's sideboard, for the same eyes.
    Sideboard(PlayerId),
    /// This seat's own hand, for a question about cards still in it
    /// (Library of Leng's discard): never a tab, since the hand is on the
    /// table already, only the zone its rows name.
    Hand,
}

impl BrowseZone {
    /// Which seat's pile this is, when it belongs to one.
    #[must_use]
    pub fn seat(self) -> Option<PlayerId> {
        match self {
            Self::Looking | Self::Battlefield | Self::Stack | Self::Hand => None,
            Self::Graveyard(p)
            | Self::Exile(p)
            | Self::Command(p)
            | Self::ShownHand(p)
            | Self::KnownTop(p)
            | Self::Library(p)
            | Self::Sideboard(p) => Some(p),
        }
    }

    /// Whether only an administrator who follows the game unseen can open it.
    #[must_use]
    pub const fn is_hidden(self) -> bool {
        matches!(self, Self::Library(_) | Self::Sideboard(_))
    }

    /// The panel a pile standing beside the table opens, when it opens one.
    ///
    /// `None` for a library, and that is the whole reason this is an
    /// `Option`: nobody may look through a library, its owner included
    /// (CR 401.2), so there is no panel for one to open and the pile beside
    /// the mat has to be inert rather than merely empty.
    #[must_use]
    pub const fn of_pile(pile: crate::layout::PileKind, player: PlayerId) -> Option<Self> {
        use crate::layout::PileKind;
        match pile {
            PileKind::Library => None,
            PileKind::Graveyard => Some(Self::Graveyard(player)),
            // The waiting place is exile, drawn apart: its cards are listed
            // where they are.
            PileKind::Exile | PileKind::Waiting => Some(Self::Exile(player)),
            PileKind::Command | PileKind::Command2 => Some(Self::Command(player)),
        }
    }

    /// How many cards are in it.
    ///
    /// The one number the deleted pile chips carried that nothing else on the
    /// sheet did. Read from the same fields [`Browser::zones`] reads, so a tab
    /// that exists is a tab with a non-zero count.
    #[must_use]
    pub fn count_in(self, view: &PlayerView) -> usize {
        let pile = |zones: &[Vec<PublicObject>], seat: PlayerId| {
            zones.get(seat.get() as usize).map_or(0, Vec::len)
        };
        match self {
            Self::Looking => view.looking_at.len(),
            Self::Battlefield => view.battlefield.len(),
            Self::Stack => view.stack.len(),
            Self::Graveyard(p) => pile(&view.graveyards, p),
            Self::Exile(p) => pile(&view.exile, p),
            Self::Command(p) => pile(&view.command, p),
            Self::Hand => view.hand.len(),
            Self::ShownHand(p) => view
                .shared_hands
                .iter()
                .find(|hand| hand.player == p)
                .map_or(0, |hand| hand.cards.len()),
            Self::KnownTop(p) => known_top(view, p).len(),
            // No view holds these; the panel counts what it was lent.
            Self::Library(_) | Self::Sideboard(_) => 0,
        }
    }

    /// What the zone is called.
    #[must_use]
    pub fn label(self) -> Phrase {
        match self {
            Self::Looking => Phrase::BrowseLooking,
            Self::Battlefield => Phrase::BrowseBattlefield,
            Self::Stack => Phrase::StackTitle,
            Self::Graveyard(_) => Phrase::BrowseGraveyard,
            Self::Exile(_) => Phrase::BrowseExile,
            Self::Command(_) => Phrase::BrowseCommand,
            Self::Hand | Self::ShownHand(_) => Phrase::BrowseHand,
            Self::KnownTop(_) => Phrase::BrowseKnown,
            Self::Library(_) => Phrase::EchoesRunLibrary,
            Self::Sideboard(_) => Phrase::BuildTabSide,
        }
    }

    /// [`Self::label`] at this moment of the game: cards shown that no
    /// question is about are ones from outside the game that the seat may
    /// play or is casting (The Holodeck, CR 400.11), so their tab says where
    /// they are and not that something was revealed.
    #[must_use]
    pub fn label_in(self, view: &PlayerView, interaction: Option<&Interaction>) -> Phrase {
        if self != Self::Looking {
            return self.label();
        }
        if interaction.is_some_and(Interaction::searches_a_library) {
            Phrase::EchoesRunLibrary
        } else if Browser::asks_nothing_of_the_shown(view, interaction) {
            Phrase::BrowseOutside
        } else {
            self.label()
        }
    }

    /// [`Self::label_in`] where only a word fits: the badge on a row.
    #[must_use]
    pub fn badge_in(self, view: &PlayerView, interaction: Option<&Interaction>) -> Phrase {
        match self.label_in(view, interaction) {
            Phrase::BrowseOutside => Phrase::BrowseOutsideShort,
            name => name,
        }
    }
}

/// Every zone with something in it, in tab order.
///
/// Free of the panel because [`Browser::sole_zone`] asks it while deciding
/// what the panel's state should *be*: a method reading nothing of `self`
/// that `self` is being built from is a borrow waiting to be a problem.
pub(super) fn zones_of(view: &PlayerView) -> Vec<BrowseZone> {
    let mut out = Vec::new();
    if !view.looking_at.is_empty() {
        out.push(BrowseZone::Looking);
    }
    if !view.stack.is_empty() {
        out.push(BrowseZone::Stack);
    }
    for seat in seats_from(view) {
        let i = seat.get() as usize;
        if view.graveyards.get(i).is_some_and(|z| !z.is_empty()) {
            out.push(BrowseZone::Graveyard(seat));
        }
        if view.exile.get(i).is_some_and(|z| !z.is_empty()) {
            out.push(BrowseZone::Exile(seat));
        }
        if view.command.get(i).is_some_and(|z| !z.is_empty()) {
            out.push(BrowseZone::Command(seat));
        }
        if view
            .shared_hands
            .iter()
            .any(|hand| hand.player == seat && !hand.cards.is_empty())
        {
            out.push(BrowseZone::ShownHand(seat));
        }
    }
    out
}

/// Seats in browsing order: the viewing seat, then the rest in seat order.
pub(super) fn seats_from(view: &PlayerView) -> Vec<PlayerId> {
    let n = view.seats.len();
    let me = view.seat.get() as usize;
    (0..n)
        .map(|i| {
            let seat = (me + i) % n;
            PlayerId::new(u8::try_from(seat).unwrap_or(0))
        })
        .collect()
}

/// The objects one zone holds, in the order the view lists them.
///
/// A seat index out of range is a malformed view rather than an empty zone,
/// but a client must not panic on one — so it reads as empty.
pub(super) fn objects_in(view: &PlayerView, zone: BrowseZone) -> &[PublicObject] {
    match zone {
        BrowseZone::Looking => &view.looking_at,
        BrowseZone::Battlefield => &view.battlefield,
        BrowseZone::Stack => &view.stack,
        BrowseZone::Graveyard(p) => pile(&view.graveyards, p),
        BrowseZone::Exile(p) => pile(&view.exile, p),
        BrowseZone::Command(p) => pile(&view.command, p),
        BrowseZone::KnownTop(p) => known_top(view, p),
        // A hand holds `HandObject`s, not public objects: `Browser::rows`
        // draws the hand cards an arrangement asks about by itself.
        BrowseZone::Hand
        | BrowseZone::ShownHand(_)
        | BrowseZone::Library(_)
        | BrowseZone::Sideboard(_) => &[],
    }
}

/// One seat's pile out of a per-seat zone list.
/// The top card of `seat`'s library, where the view shows it: one card or
/// none, and never the one beneath it.
pub(super) fn known_top(view: &PlayerView, seat: PlayerId) -> &[PublicObject] {
    let top = view.library_tops.iter().find(|top| top.owner == seat);
    top.map_or(&[], std::slice::from_ref)
}

pub(super) fn pile(zones: &[Vec<PublicObject>], seat: PlayerId) -> &[PublicObject] {
    zones.get(seat.get() as usize).map_or(&[], Vec::as_slice)
}

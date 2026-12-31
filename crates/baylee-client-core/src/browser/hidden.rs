//! What an administrator who follows a game unseen finds in the panel beside
//! the public piles: every hand, every library in its order, the sideboards,
//! and the faces of what lies face down (`docs/protocol/watching.md` §"What
//! the administrator sees"). Every other seat's panel holds nothing of it.

use super::{
    ArtSize, BrowseRow, BrowseZone, Browser, Color, Colors, Facts, Flag, ImageKey, Names, Opening,
    PlayerId, PublicObject, Query, RowStanding, SortKey, Surface,
};
use baylee_view::{AdministratorView, CardIdentity, HiddenCard};
use std::sync::Arc;

/// What a row shows only to an administrator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Secret {
    /// The card it is; `None` for a token.
    pub card: Option<CardIdentity>,
    /// Its one-based place in the library, from the top.
    pub depth: Option<usize>,
    /// Whether it lies face down where the others see it.
    pub face_down: bool,
}

impl Browser {
    /// Lends the panel the hidden cards, or takes them back with `None`. A
    /// panel that showed nothing but hidden piles shuts with them.
    pub fn show_hidden(&mut self, hidden: Option<&Arc<AdministratorView>>) {
        self.hidden = hidden.cloned();
        if self.hidden.is_none() {
            let ticked = !self.tabs.is_empty();
            self.tabs.retain(|zone| !zone.is_hidden());
            if ticked && self.tabs.is_empty() && self.open == Opening::ByHand {
                self.close();
            }
        }
    }

    /// Opens the panel on a hidden pile, a library in the order it lies in.
    /// Answers `false` where there is none to open.
    pub fn open_hidden(&mut self, zone: BrowseZone) -> bool {
        if self.hidden_count(zone).is_none_or(|cards| cards == 0) || self.for_choice() {
            return false;
        }
        self.sort = SortKey::Place;
        self.descending = false;
        self.clear_filter();
        self.open_at(zone);
        true
    }

    /// How many cards `zone` holds of the hidden ones, where it is one of
    /// their piles.
    pub(super) fn hidden_count(&self, zone: BrowseZone) -> Option<usize> {
        pile(self.hidden.as_deref()?, zone).map(<[HiddenCard]>::len)
    }

    /// The hidden piles of `seat` with something in them, in tab order.
    pub(super) fn hidden_zones(&self, seat: PlayerId) -> impl Iterator<Item = BrowseZone> + '_ {
        [
            BrowseZone::ShownHand(seat),
            BrowseZone::Library(seat),
            BrowseZone::Sideboard(seat),
        ]
        .into_iter()
        .filter(|zone| self.hidden_count(*zone).is_some_and(|cards| cards > 0))
    }

    /// The rows of a hidden pile; `None` where `zone` is none of them.
    pub(super) fn hidden_rows(
        &self,
        zone: BrowseZone,
        query: &Query,
        names: Names<'_>,
    ) -> Option<Vec<BrowseRow>> {
        let cards = pile(self.hidden.as_deref()?, zone)?;
        let library = matches!(zone, BrowseZone::Library(_));
        Some(
            cards
                .iter()
                .enumerate()
                .filter_map(|(at, card)| {
                    let secret = Secret {
                        card: card.card,
                        depth: library.then_some(at + 1),
                        face_down: false,
                    };
                    row(card, zone, secret, query, names)
                })
                .collect(),
        )
    }

    /// The row of a public object that lies face down and whose face is
    /// known here. `Some(None)` is one the filter leaves out.
    #[allow(clippy::option_option)] // "not ours to say" and "not listed" are two answers
    pub(super) fn turned_up(
        &self,
        object: &PublicObject,
        zone: BrowseZone,
        query: &Query,
        names: Names<'_>,
    ) -> Option<Option<BrowseRow>> {
        let card = self.hidden.as_deref()?.face_down(object.id)?;
        let secret = Secret {
            card: card.card,
            depth: None,
            face_down: true,
        };
        Some(row(card, zone, secret, query, names))
    }
}

fn pile(hidden: &AdministratorView, zone: BrowseZone) -> Option<&[HiddenCard]> {
    let seat = hidden.seat(zone.seat()?)?;
    match zone {
        BrowseZone::ShownHand(_) => Some(&seat.hand),
        BrowseZone::Library(_) => Some(&seat.library),
        BrowseZone::Sideboard(_) => Some(&seat.sideboard),
        _ => None,
    }
}

fn row(
    card: &HiddenCard,
    zone: BrowseZone,
    secret: Secret,
    query: &Query,
    names: Names<'_>,
) -> Option<BrowseRow> {
    let shown = (names.hidden)(card).unwrap_or_else(|| card.name.to_string());
    if !query.is_anything() && !matches(query, card, &shown, names.surface()) {
        return None;
    }
    Some(BrowseRow {
        id: card.id,
        name: shown,
        art: card
            .card
            .map(|card| ImageKey::of(card, ArtSize::Small))
            .or_else(|| {
                card.token
                    .map(|token| ImageKey::token(token, ArtSize::Small))
            }),
        zone,
        standing: RowStanding::default(),
        place: None,
        pile: None,
        mana_value: card.mana_value,
        types: card.types,
        colors: card.colors,
        token: card.token.is_some(),
        marks: super::RowMarks::default(),
        time: None,
        symbols: None,
        often: None,
        secret: Some(secret),
    })
}

/// A hidden card exposes printed facts rather than battlefield projections.
fn matches(query: &Query, card: &HiddenCard, shown: &str, surface: Surface<'_>) -> bool {
    let line = crate::card_face::projected_type_line(&crate::card_face::Characteristics {
        types: card.types,
        ..Default::default()
    });
    let letters: String = Color::ALL
        .into_iter()
        .filter(|color| card.colors.contains(*color))
        .map(Color::symbol)
        .collect();
    let flags: Vec<Flag> = [
        card.token.map(|_| Flag::Token),
        card.commander.then_some(Flag::Commander),
    ]
    .into_iter()
    .flatten()
    .collect();
    let facts = Facts {
        name: shown,
        english_name: &card.name,
        alt_names: &[],
        flavor_names: &[],
        shared_flavor_names: &[],
        type_line: &line,
        kinds: &[],
        oracle: "",
        colors: Colors::of_letters(&letters),
        identity: Colors::default(),
        mana_cost: "",
        mana_value: card.mana_value,
        power: None,
        toughness: None,
        loyalty: None,
        flags: &flags,
        card: card.card.map(|card| card.index.get()),
    };
    crate::cardquery::matches(query, &facts, surface).shown()
}

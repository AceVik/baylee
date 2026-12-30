//! What the presses of the book were written for.
//!
//! A press carries a place in the library, like every press of the lobby. The
//! library may be read anew between the moment a page is written and the
//! moment something on it is pressed, and then another deck or game has that
//! place. So the book notes what each place stood for, and a press goes to
//! that deck or game, wherever it is by now, and nowhere once it is gone.

use super::facts::{Facts, kept_as};
use crate::lobby::decks::{DecksPress as D, organizer::Action};
use crate::lobby::play::PlayPress;
use crate::lobby::replays::ReplaysPress as R;
use crate::lobby::{LobbyState, Press};

/// What the places in the presses stand for on the pages as they are written.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct Meant {
    /// The ids of the player's decks.
    decks: Vec<String>,
    /// The published decks and the recorded games on the pages, by their
    /// places.
    house: Vec<(usize, String)>,
    games: Vec<(usize, String)>,
}

impl Meant {
    pub(super) fn of(facts: &Facts) -> Self {
        let house = facts.shelf.decks.iter().filter(|_| facts.shelf.house);
        let games = facts.story.games.iter();
        Self {
            decks: facts.library.clone(),
            house: house
                .filter_map(|shown| Some((shown.deck.index?, shown.id.clone())))
                .collect(),
            games: games
                .filter_map(|game| Some((game.recorded.as_ref()?.entry, game.key.clone())))
                .collect(),
        }
    }
}

impl LobbyState {
    /// The press as the open book meant it: with the place its deck or game
    /// has now, and none when that is gone. Any other press stays as it is,
    /// and so does one of a sheet that lies over the book.
    pub(crate) fn as_meant(&self, press: Press) -> Option<Press> {
        let written = self.book_open() && !crate::lobby::over::covers_the_page(self);
        let Some(meant) = self.meant.as_ref().filter(|_| written) else {
            return Some(press);
        };
        let deck = |at: usize| {
            let id = meant.decks.get(at)?;
            self.lobby.decks().iter().position(|deck| deck.id == *id)
        };
        let house = |at: usize| {
            let (_, id) = meant.house.iter().find(|(place, _)| *place == at)?;
            let house = &self.lobby.library().house;
            house.iter().position(|deck| deck.id == *id)
        };
        let game = |at: usize| {
            let (_, key) = meant.games.iter().find(|(place, _)| *place == at)?;
            let mut entries = self.replays.library.entries().iter();
            entries.position(|entry| kept_as(entry) == *key)
        };
        Some(match press {
            Press::Decks(press) => Press::Decks(match press {
                D::Edit(at) => D::Edit(deck(at)?),
                D::Rename(at) => D::Rename(deck(at)?),
                D::Duplicate(at) => D::Duplicate(deck(at)?),
                D::History(at) => D::History(deck(at)?),
                D::Favourite(at) => D::Favourite(deck(at)?),
                D::Delete(at) => D::Delete(deck(at)?),
                D::Filing(Action::File(at)) => D::Filing(Action::File(deck(at)?)),
                D::Filing(Action::Into(at, group)) => D::Filing(Action::Into(deck(at)?, group)),
                D::Preview(at) => D::Preview(house(at)?),
                D::Add(at) => D::Add(house(at)?),
                D::AddAndUse(at) => D::AddAndUse(house(at)?),
                other => other,
            }),
            Press::Play(PlayPress::PickDeck(at)) => Press::Play(PlayPress::PickDeck(deck(at)?)),
            Press::Replays(press) => Press::Replays(match press {
                R::Watch(at) => R::Watch(game(at)?),
                R::WatchFrom(at, from) => R::WatchFrom(game(at)?, from),
                R::Archive(at) => R::Archive(game(at)?),
                R::Unarchive(at) => R::Unarchive(game(at)?),
                R::Share(at, shared) => R::Share(game(at)?, shared),
                other => other,
            }),
            other => other,
        })
    }
}

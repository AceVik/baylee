//! What the book says, read from the lobby.

use crate::lobby::LobbyState;
use crate::lobby::header::{self, activity};
use crate::shellkit::header::Reach;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::lobby::home::News;
use baylee_client_core::lobby::home::book::{Book, Deck, Line, Record, Seal};
use baylee_client_core::lobby::shelf::format_label;
use baylee_client_core::lobby::strips::{self, Strip};
use bevy::prelude::*;

/// The player's seals, told by the module that reads their medals.
#[derive(Resource, Default, PartialEq, Clone, Debug)]
pub(in crate::lobby) struct Seals(pub(in crate::lobby) Vec<Seal>);

/// The games of every deck together, as the card over the player's own name
/// counts them.
fn record(prefs: Option<&crate::prefs::Prefs>) -> Option<Record> {
    let mut all = Record::default();
    for deck in prefs?.all().deck_stats.values() {
        all.games = all.games.saturating_add(deck.games_played);
        all.won = all.won.saturating_add(deck.wins.min(deck.games_played));
        all.streak = all.streak.max(deck.best_streak);
    }
    (all.games > 0).then_some(all)
}

/// Everything the book says about this lobby, with the player's rank, their
/// seals, their games and the version there is news of.
pub(super) fn book(
    state: &LobbyState,
    (rank, seals, prefs): (Option<String>, &Seals, Option<&crate::prefs::Prefs>),
    version: Option<&str>,
) -> Book {
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let connected = !lobby.offline() && activity::reach(state) != Reach::Offline;
    let waits = strips::strip(lobby).map(|strip| match strip {
        Strip::Playing { .. } => News::Game,
        Strip::Seated { .. } => News::Table,
    });
    let deck = lobby.next_deck().map(|deck| Deck {
        name: deck.name.clone(),
        format: if deck.format.is_empty() {
            String::new()
        } else {
            format_label(lang, &deck.format)
        },
    });
    if !connected {
        return Book {
            name: Phrase::HomeGuest.text(lang).into(),
            waits,
            deck,
            ways: vec![Line::Decks, Line::Connect],
            ..Book::default()
        };
    }
    let handle = header::handle(state).unwrap_or_default();
    let (name, tag) = handle
        .rsplit_once('#')
        .map_or((handle.as_str(), None), |(name, tag)| {
            (name, Some(format!("#{tag}")))
        });
    Book {
        connected,
        name: name.trim().into(),
        tag,
        rank,
        waits,
        deck,
        news: version.map(|version| News::Version(version.into()).text(lang)),
        seals: seals.0.clone(),
        record: record(prefs),
        ways: vec![Line::Profile, Line::Games, Line::Decks, Line::Customize],
    }
}

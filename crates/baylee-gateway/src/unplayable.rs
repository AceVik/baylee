//! Decks with cards this gateway cannot play.
//!
//! Every real card may be in a stored deck: a player imports the deck they
//! own, sees what is missing and replaces it, and the gateway learns what its
//! decks are waiting for. No game may hold one. So a deck is **read** with
//! them ([`crate::routes::tables::read_deck`]) and **refused** with them
//! ([`crate::routes::tables::loaded_deck`], which is how every game, room,
//! duel and challenge gets its deck), and the refusal names every such card.
//!
//! What counts is [`baylee_cards::plays`], asked of this build each time: a
//! stored row names a card by its English name and never by a pool index, so
//! a deck becomes playable with the update that brings its last card, and
//! nothing stored has to change.

use axum::http::StatusCode;
use axum::response::Json;
use baylee_core::ids::CardIndex;
use serde::Serialize;

use crate::{ErrorBody, err_saying};

/// A card a deck was refused for.
///
/// @description A card no game on this gateway takes, in a deck that was
/// refused for it.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Unplayable {
    /// @description Its registry index, as `/pool` has it.
    pub(crate) index: u32,
    /// @description Its English name.
    pub(crate) name: String,
}

/// `409`, naming the deck and every card of it that cannot be played, in the
/// sentence for a person and as a list for a client that offers to replace
/// them.
pub(crate) fn refusal(deck: &str, cards: &[CardIndex]) -> (StatusCode, Json<ErrorBody>) {
    let (status, Json(mut body)) = err_saying(
        StatusCode::CONFLICT,
        format!(
            "the deck \u{201c}{deck}\u{201d} is not ready to play: {}",
            baylee_cards::decks::unplayable_in_english(cards)
        ),
    );
    body.unplayable = cards
        .iter()
        .map(|card| Unplayable {
            index: card.get(),
            name: baylee_cards::known(*card).map_or_else(String::new, |def| def.name().to_owned()),
        })
        .collect();
    (status, Json(body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_names_every_card_for_a_person_and_for_a_program() {
        let cards: Vec<CardIndex> = ["Chaos Orb", "Shahrazad", "Falling Star"]
            .into_iter()
            .map(|name| baylee_cards::decks::known_by_name(name).expect("a real card"))
            .collect();
        let (status, Json(body)) = refusal("Old Friends", &cards);
        assert_eq!(status, StatusCode::CONFLICT);
        let said = serde_json::to_value(&body).unwrap();
        assert_eq!(
            said["error"],
            "the deck \u{201c}Old Friends\u{201d} is not ready to play: 3 cards cannot be \
             played yet: Chaos Orb, Shahrazad and Falling Star"
        );
        assert_eq!(said["unplayable"][2]["name"], "Falling Star");
        assert_eq!(said["unplayable"][0]["index"], cards[0].get());
        assert!(
            said.get("refusal").is_none(),
            "an older client would show a general sentence in place of the names"
        );
    }
}

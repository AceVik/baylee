//! Reality Scramble — {2}{R}{R} — Sorcery
//! Oracle: Put target permanent you own on the bottom of your library. Reveal cards from the top of your library until you reveal a card that shares a card type with that permanent. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
//! Oracle: Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
//! Set: C18 #25 — Commander 2018 | Scryfall ID: 34337c23-5dad-4ea3-84e9-aae7e34b2b17 | Oracle ID: afad2e76-4b53-4884-8f96-ba68b0808990
// GENERATED STUB — implement abilities + tests, see docs/card-dsl.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REALITY_SCRAMBLE,
    oracle_id = "afad2e76-4b53-4884-8f96-ba68b0808990",
    scryfall_id = "34337c23-5dad-4ea3-84e9-aae7e34b2b17",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Reality Scramble",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

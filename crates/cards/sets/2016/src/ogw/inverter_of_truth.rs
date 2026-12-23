//! Inverter of Truth — {2}{B}{B} — Creature — Eldrazi
//! Oracle: Devoid (This card has no color.)
//! Oracle: Flying
//! Oracle: When this creature enters, exile all cards from your library face down, then shuffle all cards from your graveyard into your library.
//! Set: OGW #72 — Oath of the Gatewatch | Scryfall ID: 88c9d8c5-333b-4281-b923-b4a060927bbc | Oracle ID: 941350ba-30e2-4549-865f-ca1bd7626782
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::INVERTER_OF_TRUTH,
    oracle_id = "941350ba-30e2-4549-865f-ca1bd7626782",
    scryfall_id = "88c9d8c5-333b-4281-b923-b4a060927bbc",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::DEVOID.union(KeywordSet::FLYING),
    faces = &[face!(
        name = "Inverter of Truth",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELDRAZI],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::ExileFaceDown {
                cards: HiddenCards::Top {
                    library: PlayerRel::You,
                    count: Amount::LibrarySize(PlayerRel::You)
                },
                seen_by: HiddenSight::Nobody
            },
            Effect::ShuffleGraveyardIntoLibrary
        ]
    ),],
);

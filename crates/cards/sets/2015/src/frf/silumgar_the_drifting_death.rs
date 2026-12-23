//! Silumgar, the Drifting Death — {4}{U}{B} — Legendary Creature — Dragon
//! Oracle: Flying, hexproof
//! Oracle: Whenever a Dragon you control attacks, creatures defending player controls get -1/-1 until end of turn.
//! Set: C17 #194 — Commander 2017 | Scryfall ID: ca5afa5e-6e8d-4390-8de5-217413807d89 | Oracle ID: b26c91d9-87de-45f7-a24c-bbe0cef3a35c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_DRAGON: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::HasSubtype(subtypes::creature::DRAGON),
]);

card!(
    index = index::SILUMGAR_THE_DRIFTING_DEATH,
    oracle_id = "b26c91d9-87de-45f7-a24c-bbe0cef3a35c",
    scryfall_id = "ca5afa5e-6e8d-4390-8de5-217413807d89",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::HEXPROOF),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Silumgar, the Drifting Death",
        mana_cost = mana!("{4}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(3),
        toughness = Some(7),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&YOUR_DRAGON),
        &[Effect::PumpFilter {
            filter: &Filter::CREATURE,
            controlled_by: Some(PlayerRel::DefendingPlayer),
            power: Amount::NegXFixed(1),
            toughness: Amount::NegXFixed(1),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }]
    ),],
);

//! Eater of Days — {4} — Artifact Creature — Leviathan
//! Oracle: Flying, trample
//! Oracle: When this creature enters, you skip your next two turns.
//! Set: DST #120 — Darksteel | Scryfall ID: ef6870db-8aca-4aee-8e4d-c56a7d8dc242 | Oracle ID: 205f6384-7203-42ed-bc0f-8803cf1f4514
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::EATER_OF_DAYS,
    oracle_id = "205f6384-7203-42ed-bc0f-8803cf1f4514",
    scryfall_id = "ef6870db-8aca-4aee-8e4d-c56a7d8dc242",
    keywords = KeywordSet::FLYING.union(KeywordSet::TRAMPLE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Eater of Days",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::LEVIATHAN],
        power = Some(9),
        toughness = Some(8),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::SkipNextTurn, Effect::SkipNextTurn]
    ),],
);

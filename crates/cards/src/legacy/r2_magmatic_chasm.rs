//! Magmatic Chasm as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static EFFECT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
]);

card!(
    index = index::MAGMATIC_CHASM,
    oracle_id = "6cfd2cd8-a86e-48fe-a85a-9a3444b5030c",
    scryfall_id = "d4d5de8b-0286-4fca-86fd-e983a91f4a8c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Magmatic Chasm",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::continuous(
        &EFFECT1,
        Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
        Duration::UntilEndOfTurn
    )]),],
);

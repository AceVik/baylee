//! Seismic Stomp as rules revision 2 holds it: the definition the reader wrote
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
    index = index::SEISMIC_STOMP,
    oracle_id = "a1d02a70-2543-45c6-a9a1-c1941f2f68f3",
    scryfall_id = "d7bb50b1-e65c-4d56-8705-f20f6fa1ca12",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Seismic Stomp",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::continuous(
        &EFFECT1,
        Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
        Duration::UntilEndOfTurn
    )]),],
);

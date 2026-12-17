//! Tectonic Rift as rules revision 2 holds it: the definition the reader wrote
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
    index = index::TECTONIC_RIFT,
    oracle_id = "b94fcdd2-7e50-439c-b5eb-aaa9ec7dee08",
    scryfall_id = "abf90bd1-fa00-4af6-aa76-bd6fca7b0ac4",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tectonic Rift",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::LAND)),
            Effect::continuous(
                &EFFECT1,
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
    ),],
);

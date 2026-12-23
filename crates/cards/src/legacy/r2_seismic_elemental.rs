//! Seismic Elemental as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EFFECT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasKeyword(KeywordSet::FLYING)),
]);

card!(
    index = index::SEISMIC_ELEMENTAL,
    oracle_id = "61ec78da-979c-45cf-8be6-12aa24dc833a",
    scryfall_id = "9dcec0d7-897e-4593-bd09-460207e28c90",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Seismic Elemental",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::continuous(
            &EFFECT1,
            Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
            Duration::UntilEndOfTurn
        )]
    ),],
);

//! Mournwillow as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EFFECT1: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtMost(2)]);

card!(
    index = index::MOURNWILLOW,
    oracle_id = "742f6478-7c9e-43a4-81c1-09383fe65dad",
    scryfall_id = "45aa37d8-6765-443f-9b70-200fecf8fa1e",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mournwillow",
        mana_cost = mana!("{1}{B}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PLANT, subtypes::creature::SKELETON],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::continuous(
            &EFFECT1,
            Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
            Duration::UntilEndOfTurn
        )],
        condition = Some(Condition::GraveyardTypesAtLeast(4))
    ),],
);

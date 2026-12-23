//! Hero of Oxid Ridge as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EFFECT1: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtMost(1)]);

card!(
    index = index::HERO_OF_OXID_RIDGE,
    oracle_id = "f18799c4-ec54-4435-be51-03ea25809289",
    scryfall_id = "1a516bce-3d2d-4e0f-afc7-27be3d88848c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::HASTE.union(KeywordSet::BATTLE_CRY),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Hero of Oxid Ridge",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(4),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::continuous(
            &EFFECT1,
            Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
            Duration::UntilEndOfTurn
        )]
    ),],
);

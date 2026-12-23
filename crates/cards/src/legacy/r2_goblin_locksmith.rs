//! Goblin Locksmith as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EFFECT1: Filter = Filter::And(&[Filter::CREATURE, Filter::HasKeyword(KeywordSet::DEFENDER)]);

card!(
    index = index::GOBLIN_LOCKSMITH,
    oracle_id = "d692adcf-8ab5-4208-85d1-c75285a85c59",
    scryfall_id = "cf2bed0a-990a-499a-af0a-52b77557d7cb",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Goblin Locksmith",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOBLIN, subtypes::creature::ROGUE],
        power = Some(2),
        toughness = Some(1),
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

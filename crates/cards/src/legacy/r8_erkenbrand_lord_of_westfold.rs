//! Erkenbrand, Lord of Westfold before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::HUMAN),
        Filter::Another,
        Filter::ControlledByYou,
    ]),
]);

card!(
    index = index::ERKENBRAND_LORD_OF_WESTFOLD,
    oracle_id = "8cac919f-3bb8-49cb-b4e4-4dd0dcd7746c",
    scryfall_id = "38f81e68-cddd-47f4-b1d1-a297c3298c25",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Erkenbrand, Lord of Westfold",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::PumpFilter {
            filter: &Filter::YOUR_CREATURE,
            controlled_by: None,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }]
    ),],
);

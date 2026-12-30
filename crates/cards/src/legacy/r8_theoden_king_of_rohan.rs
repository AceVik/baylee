//! Théoden, King of Rohan before the revision 9 correction. `COMPAT(rules_revision 9)`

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
    index = index::THEODEN_KING_OF_ROHAN,
    oracle_id = "e739e3ce-4c5e-4172-a9de-adf66ca6588c",
    scryfall_id = "f6dcd1ca-4943-46e4-bb5d-c14949e21e23",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Théoden, King of Rohan",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::NOBLE],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::PumpTarget {
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::DOUBLE_STRIKE,
            duration: Duration::UntilEndOfTurn
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);

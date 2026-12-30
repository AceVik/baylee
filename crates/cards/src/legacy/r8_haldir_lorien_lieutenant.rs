//! Haldir, Lórien Lieutenant before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ELF),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::HALDIR_LORIEN_LIEUTENANT,
    oracle_id = "653217b1-1e92-49a7-81d9-fc4d70d4f27f",
    scryfall_id = "440e5796-9264-4649-bf2f-58826dd0352c",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Haldir, Lórien Lieutenant",
        mana_cost = mana!("{X}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::SOLDIER],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::P1P1,
            amount: Amount::X
        }],
    ),],
    abilities = &[activated!(
        cost!("{5}{G}"),
        &[Effect::PumpFilter {
            filter: &PUMP_ALL1,
            controlled_by: None,
            power: Amount::CountersOnSource(CounterKind::P1P1),
            toughness: Amount::CountersOnSource(CounterKind::P1P1),
            keywords: KeywordSet::VIGILANCE,
            duration: Duration::UntilEndOfTurn
        }]
    ),],
);

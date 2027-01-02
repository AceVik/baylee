//! Sisterhood of Karn as rules revision 9 holds it: a card cast from another
//! player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::SISTERHOOD_OF_KARN,
    oracle_id = "b32484ee-c7d8-472d-818f-2c37783d028a",
    scryfall_id = "4b94f939-5f3b-4b55-8514-b7d296509ac1",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sisterhood of Karn",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CLERIC],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }],
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[Effect::DoubleCountersFilter {
            filter: &Filter::This,
            kind: CounterKind::P1P1
        }]
    ),],
);

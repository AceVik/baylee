//! Moonmist before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static STATE1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
]);

static EFFECT2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::WEREWOLF)),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::WOLF)),
]);

card!(
    index = index::MOONMIST,
    oracle_id = "2c306e87-e3c8-4066-9be5-570e2f2d6bad",
    scryfall_id = "57153c3f-9e55-418c-b67b-36901f29f9c1",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Moonmist",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::SetState {
            subject: StateSubject::BattlefieldFilter(&STATE1),
            transition: StateTransition::Transform,
            if_cant: &[]
        },
        Effect::continuous(
            &EFFECT2,
            Modifier::PreventDamageFromIt,
            Duration::UntilEndOfTurn
        )
    ]),],
);

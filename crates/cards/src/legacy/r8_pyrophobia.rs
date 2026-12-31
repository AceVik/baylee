//! Pyrophobia before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EFFECT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::COWARD),
]);

card!(
    index = index::PYROPHOBIA,
    oracle_id = "fa70903d-3c8b-49f7-8817-f708b5ba250f",
    scryfall_id = "c21eb17f-0c2c-4f46-8538-ca93e32c43cf",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Pyrophobia",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(3),
                target: TargetSpec::Object(&Filter::CREATURE)
            },
            Effect::continuous(
                &EFFECT1,
                Modifier::CantBlock(&Filter::Any),
                Duration::UntilEndOfTurn
            )
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);

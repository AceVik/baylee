//! Pyrophobia as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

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
                Modifier::AddKeyword(KeywordSet::CANT_BLOCK),
                Duration::UntilEndOfTurn
            )
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);

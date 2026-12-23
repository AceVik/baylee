//! Havoc Eater — {5}{R}{R} — Creature — Elemental
//! Oracle: Flying
//! Oracle: When this creature enters, for each opponent, goad up to one target creature that opponent controls. Put X +1/+1 counters on this creature, where X is the total power of creatures goaded this way.
//! Set: MKC #31 — Murders at Karlov Manor Commander | Scryfall ID: 17054e75-d801-4962-83c1-0b52e7b65f66 | Oracle ID: 769c511c-37ce-4a9d-85f8-1ba91c2daf82
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HAVOC_EATER,
    oracle_id = "769c511c-37ce-4a9d-85f8-1ba91c2daf82",
    scryfall_id = "17054e75-d801-4962-83c1-0b52e7b65f66",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Havoc Eater",
        mana_cost = mana!("{5}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::Goad {
                target: TargetSpec::ObjectOfEachOpponent(&Filter::CREATURE)
            },
            Effect::RememberTargetsThen {
                then: &[Effect::AddCounterFilter {
                    filter: &Filter::This,
                    kind: CounterKind::P1P1,
                    amount: Amount::RememberedPower
                }]
            }
        ],
        targets = Some(TargetReq::up_to(
            TargetSpec::ObjectOfEachOpponent(&Filter::CREATURE),
            255
        ))
    ),],
);

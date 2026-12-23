//! Silumgar's Scorn — {U}{U} — Instant
//! Oracle: As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
//! Oracle: Counter target spell unless its controller pays {1}. If you revealed a Dragon card or controlled a Dragon as you cast this spell, counter that spell instead.
//! Set: DTK #78 — Dragons of Tarkir | Scryfall ID: 077bee72-62f6-4d90-8557-ff9cac42ec9a | Oracle ID: 1fb3b5a3-ca4b-4cbf-ab58-71c960f3efd0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_DRAGON: Filter = Filter::HasSubtype(subtypes::creature::DRAGON);

card!(
    index = index::SILUMGAR_S_SCORN,
    oracle_id = "1fb3b5a3-ca4b-4cbf-ab58-71c960f3efd0",
    scryfall_id = "077bee72-62f6-4d90-8557-ff9cac42ec9a",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Silumgar's Scorn",
        mana_cost = mana!("{U}{U}"),
        types = TypeSet::INSTANT,
        optional_cost = Some(cost!(RevealFromHand(&A_DRAGON))),
    ),],
    abilities = &[spell!(
        &[Effect::IfCondition {
            condition: Condition::Any(&[
                Condition::OptionalCostPaid,
                Condition::ControlledSubtypeOnCast(subtypes::creature::DRAGON)
            ]),
            then: &[Effect::CounterTargetSpell],
            otherwise: &[Effect::PlayerMayPayOr {
                player: PlayerRel::ControllerOfTarget,
                mana: Amount::Fixed(1),
                effect: &Effect::CounterTargetSpell
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
    ),],
);

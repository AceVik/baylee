//! Tiger-Tribe Hunter — {3}{R}{R} — Creature — Human Barbarian
//! Oracle: Trample
//! Oracle: Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, you may sacrifice another creature. When you do, this creature deals damage equal to the sacrificed creature's power to target creature.
//! Set: AFR #163 — Adventures in the Forgotten Realms | Scryfall ID: 46e0c229-aa31-4c79-bafe-28a8d8e64c61 | Oracle ID: d5b4e9fd-3df6-4d1d-8135-d7c8615b05a7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TIGER_TRIBE_HUNTER,
    oracle_id = "d5b4e9fd-3df6-4d1d-8135-d7c8615b05a7",
    scryfall_id = "46e0c229-aa31-4c79-bafe-28a8d8e64c61",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tiger-Tribe Hunter",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::BARBARIAN],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PlayerMayPayCostThen {
            player: PlayerRel::You,
            cost: &CostPart::Sacrifice(&Filter::ANOTHER_CREATURE_YOU_CONTROL),
            effect: &Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Always,
                once: true,
                condition: None,
                targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
                remember: TriggerRemember::SacrificedObject,
                effects: &[Effect::DealDamage {
                    amount: Amount::EventPower,
                    target: TargetSpec::Object(&Filter::CREATURE)
                }]
            }
        }],
        condition = Some(Condition::TriggerOnly(&Condition::AmountAtLeast(
            Amount::TotalPowerAmong(&Filter::ATTACKING_CREATURE),
            6
        )))
    ),],
);

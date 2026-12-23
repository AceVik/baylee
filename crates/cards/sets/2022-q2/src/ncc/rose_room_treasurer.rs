//! Rose Room Treasurer — {3}{R} — Creature — Ogre Warrior
//! Oracle: Alliance — Whenever another creature you control enters, create a Treasure token if this is the first or second time this ability has resolved this turn. Otherwise, you may pay {X}. When you do, this creature deals X damage to any target.
//! Set: NCC #51 — New Capenna Commander | Scryfall ID: 2167439d-792d-471e-9137-ee46dbf7a82d | Oracle ID: d73f02e0-53fa-4437-ab3a-89a9a1db27c5
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ROSE_ROOM_TREASURER,
    oracle_id = "d73f02e0-53fa-4437-ab3a-89a9a1db27c5",
    scryfall_id = "2167439d-792d-471e-9137-ee46dbf7a82d",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rose Room Treasurer",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::OGRE, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&Filter::ANOTHER_CREATURE_YOU_CONTROL),
        &[Effect::IfCondition {
            condition: Condition::AmountCompare {
                left: &Amount::ResolutionsThisTurn,
                op: AmountCmp::AtMost,
                right: &Amount::Fixed(2)
            },
            then: &[Effect::CreateToken {
                token: &generated_tokens::TREASURE
            }],
            otherwise: &[Effect::MayDo {
                effects: &[Effect::ChooseNumberEx {
                    chooser: PlayerRel::You,
                    min: Amount::Fixed(0),
                    max: Amount::Fixed(u32::MAX),
                    prompt: NumberChoiceKind::ManaPayment,
                    pay_cost: Some(VariablePayKind::GenericMana),
                    then: &[Effect::ReflexiveTrigger {
                        when: ReflexiveWhen::Always,
                        once: true,
                        condition: None,
                        targets: Some(TargetReq::one(TargetSpec::AnyTarget)),
                        remember: TriggerRemember::None,
                        effects: &[Effect::DealDamage {
                            amount: Amount::EventAmount,
                            target: TargetSpec::AnyTarget
                        }]
                    }]
                }]
            }]
        }]
    ),],
);

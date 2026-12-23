//! Biting-Palm Ninja — {2}{B} — Creature — Human Ninja
//! Oracle: Ninjutsu {2}{B}
//! Oracle: This creature enters with a menace counter on it.
//! Oracle: Whenever this creature deals combat damage to a player, you may remove a menace counter from it. When you do, that player reveals their hand and you choose a nonland card from it. Exile that card.
//! Set: NEO #88 — Kamigawa: Neon Dynasty | Scryfall ID: 3017df51-67ae-4c3d-8210-086f83bc2040 | Oracle ID: 5c22447b-7a7f-4a27-8d3b-1bb664ea94c3
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BITING_PALM_NINJA,
    oracle_id = "5c22447b-7a7f-4a27-8d3b-1bb664ea94c3",
    scryfall_id = "3017df51-67ae-4c3d-8210-086f83bc2040",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Biting-Palm Ninja",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::NINJA],
        power = Some(3),
        toughness = Some(3),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::Menace,
            amount: Amount::Fixed(1)
        }],
    ),],
    abilities = &[
        activated!(
            cost!("{2}{B}", ReturnUnblockedAttacker),
            &[Effect::PutNinjutsuOntoBattlefield],
            zone = ActivationZone::Hand,
            condition = Some(Condition::InCombatAfterBlockers)
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::IfCondition {
                condition: Condition::CountersOnSelf(CounterKind::Menace, 1),
                then: &[Effect::MayDo {
                    effects: &[
                        Effect::RemoveCounterSelf {
                            kind: CounterKind::Menace,
                            n: 1
                        },
                        Effect::ReflexiveTrigger {
                            when: ReflexiveWhen::ThisWay(ThisWay::CountersRemoved(
                                CounterKind::Menace
                            )),
                            once: true,
                            condition: None,
                            targets: None,
                            remember: TriggerRemember::EventObject,
                            effects: &[
                                Effect::RevealHand {
                                    who: PlayerRel::EventPlayer
                                },
                                Effect::ChooseCard {
                                    chooser: PlayerRel::You,
                                    zone: ChooseZone::Hand(PlayerRel::EventPlayer),
                                    filter: &Filter::NONLAND,
                                    min: 1,
                                    max: Amount::Fixed(1),
                                    movement: ChooseMove::Exile,
                                    then: &[]
                                }
                            ]
                        }
                    ]
                }],
                otherwise: &[]
            }]
        ),
    ],
);

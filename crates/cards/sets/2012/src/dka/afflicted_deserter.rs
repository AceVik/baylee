//! Afflicted Deserter // Werewolf Ransacker — {3}{R} — Creature — Human Werewolf // Creature — Werewolf
//! Oracle: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//! Oracle: Whenever this creature transforms into Werewolf Ransacker, you may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals 3 damage to that artifact's controller.
//! Oracle: At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
//! Set: DKA #81 — Dark Ascension | Scryfall ID: a2c044c0-3625-4bdf-9445-b462394cecae | Oracle ID: 52adc761-1a0a-43d1-a706-41a92bb7880c
//! Face: Afflicted Deserter — {3}{R} — Creature — Human Werewolf
//! Face: Werewolf Ransacker —  — Creature — Werewolf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AFFLICTED_DESERTER,
    oracle_id = "52adc761-1a0a-43d1-a706-41a92bb7880c",
    scryfall_id = "a2c044c0-3625-4bdf-9445-b462394cecae",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Afflicted Deserter",
            mana_cost = mana!("{3}{R}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WEREWOLF],
            power = Some(3),
            toughness = Some(2),
            abilities = &[triggered!(
                Trigger::StepBegin {
                    step: StepKind::Upkeep,
                    whose: PlayerRel::EachPlayer
                },
                &[Effect::TransformSource],
                condition = Some(Condition::NoSpellsCastLastTurn)
            ),],
        ),
        face!(
            name = "Werewolf Ransacker",
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::WEREWOLF],
            power = Some(5),
            toughness = Some(4),
            abilities = &[
                triggered!(
                    Trigger::TransformsIntoThis,
                    &[Effect::MayDo {
                        effects: &[
                            Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT)),
                            Effect::IfCondition {
                                condition: Condition::AmountAtLeast(
                                    Amount::ThisWay(ThisWay::Died(&Filter::Any)),
                                    1
                                ),
                                then: &[Effect::DealDamageToTargetController {
                                    amount: Amount::Fixed(3)
                                }],
                                otherwise: &[]
                            }
                        ]
                    }],
                    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
                ),
                triggered!(
                    Trigger::StepBegin {
                        step: StepKind::Upkeep,
                        whose: PlayerRel::EachPlayer
                    },
                    &[Effect::TransformSource],
                    condition = Some(Condition::APlayerCastLastTurnAtLeast(2))
                ),
            ],
            castable_from_hand = false,
            color_indicator = ColorSet::from_slice(&[Color::Red]),
        ),
    ],
);

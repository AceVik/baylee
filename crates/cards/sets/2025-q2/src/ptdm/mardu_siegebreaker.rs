//! Mardu Siegebreaker — {1}{R}{W}{B} — Creature — Human Warrior
//! Oracle: Deathtouch, haste
//! Oracle: When this creature enters, exile up to one other target creature you control until this creature leaves the battlefield.
//! Oracle: Whenever this creature attacks, for each opponent, create a tapped token that's a copy of the exiled card attacking that opponent. At the beginning of your next end step, sacrifice those tokens.
//! Set: TDM #206 — Tarkir: Dragonstorm | Scryfall ID: 3044b232-edf4-4000-9273-cc4653ad653a | Oracle ID: 1f82e4b9-e67f-4f34-ac4c-57b0b300ee42
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_OF_YOURS: Filter = Filter::ANOTHER_CREATURE_YOU_CONTROL;

card!(
    index = index::MARDU_SIEGEBREAKER,
    oracle_id = "1f82e4b9-e67f-4f34-ac4c-57b0b300ee42",
    scryfall_id = "3044b232-edf4-4000-9273-cc4653ad653a",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Black, Color::Red]),
    keywords = KeywordSet::DEATHTOUCH.union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mardu Siegebreaker",
        mana_cost = mana!("{1}{R}{W}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::exile_until(
                TargetSpec::Object(&ANOTHER_OF_YOURS),
                ExileUntil::SourceLeavesBattlefield
            )],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&ANOTHER_OF_YOURS)))
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::ForEachPlayer {
                    players: PlayerRel::EachOpponent,
                    effects: &[
                        Effect::AttacksWhom {
                            whom: PlayerRel::EventPlayer,
                            or_planeswalker: false
                        },
                        Effect::RepeatEachObject {
                            zone: ZoneSel::LinkedExile,
                            filter: &Filter::Any,
                            only_found: false,
                            then: &[Effect::CreateTokenCopy {
                                target: TargetSpec::EventObject,
                                controller: PlayerRel::You,
                                amount: Amount::Fixed(1),
                                mods: &[],
                                tapped: true,
                                attacking: true,
                                haste_until_eot: false,
                                cleanup: CopyCleanup::None
                            }]
                        }
                    ]
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: Some(PlayerRel::You),
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EachCreatedToken,
                    effects: &[Effect::SacrificeObject {
                        target: TargetSpec::EventObject
                    }]
                }
            ]
        ),
    ],
);

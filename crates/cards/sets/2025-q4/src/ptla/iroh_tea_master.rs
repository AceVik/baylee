//! Iroh, Tea Master — {1}{R}{W} — Legendary Creature — Human Citizen Ally
//! Oracle: When Iroh enters, create a Food token.
//! Oracle: At the beginning of combat on your turn, you may have target opponent gain control of target permanent you control. When you do, create a 1/1 white Ally creature token. Put a +1/+1 counter on that token for each permanent you own that your opponents control.
//! Set: TLA #228 — Avatar: The Last Airbender | Scryfall ID: d1f5e10d-0a89-4129-9717-a921f20d3616 | Oracle ID: 87adda41-113b-4126-8978-25a258b31bdd
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use crate::tokens::ALLY_1_1_WHITE;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOURS_ELSEWHERE: Filter = Filter::And(&[Filter::OwnedByYou, Filter::ControlledByOpponent]);

card!(
    index = index::IROH_TEA_MASTER,
    oracle_id = "87adda41-113b-4126-8978-25a258b31bdd",
    scryfall_id = "d1f5e10d-0a89-4129-9717-a921f20d3616",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Iroh, Tea Master",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::CITIZEN,
            subtypes::creature::ALLY
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::FOOD
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[
                    Effect::WithSecondTarget(&[Effect::GainControlEx {
                        target: TargetSpec::Object(&Filter::ControlledByYou),
                        to: PlayerRel::FirstTargetPlayerOrController,
                        duration: Duration::Permanent,
                        untap: false,
                        haste_until_eot: false
                    }]),
                    Effect::ReflexiveTrigger {
                        when: ReflexiveWhen::ThisWay(ThisWay::ControlChanged),
                        once: true,
                        condition: None,
                        targets: None,
                        remember: TriggerRemember::None,
                        effects: &[Effect::CreateTokenThenCounters {
                            token: &ALLY_1_1_WHITE,
                            kind: CounterKind::P1P1,
                            amount: Amount::CountOf {
                                filter: &YOURS_ELSEWHERE,
                                zone: ZoneSel::Battlefield
                            }
                        }]
                    }
                ]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent)),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ControlledByYou)))
        ),
    ],
);

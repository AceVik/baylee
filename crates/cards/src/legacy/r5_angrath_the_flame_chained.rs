//! Angrath, the Flame-Chained as rules revision 5 holds it: "sacrifice it" was
//! done by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COND1: Filter = Filter::CmcAtMost(3);

card!(
    index = index::ANGRATH_THE_FLAME_CHAINED,
    oracle_id = "092ceffb-1ee4-452c-b15e-5b79267d42a6",
    scryfall_id = "a4d76d03-4fcf-42f8-8c2e-ad6b03d58677",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Angrath, the Flame-Chained",
        mana_cost = mana!("{3}{B}{R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::ANGRATH],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[
                Effect::DiscardForPlayers {
                    who: PlayerRel::Opponent,
                    count: 1
                },
                Effect::LoseLife {
                    amount: Amount::Fixed(2),
                    target: PlayerRel::Opponent
                }
            ]
        ),
        loyalty!(
            -3,
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::GainControl,
                    Duration::UntilEndOfTurn
                ),
                Effect::UntapTarget,
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::HASTE,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: None,
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::FirstTarget,
                    effects: &[Effect::IfCondition {
                        condition: Condition::ObjectMatches {
                            what: &TargetSpec::EventObject,
                            filter: &COND1
                        },
                        then: &[Effect::SacrificeEvent],
                        otherwise: &[]
                    }]
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        loyalty!(
            -8,
            &[Effect::RepeatEach {
                domain: RepeatDomain::EachOpponent,
                effects: &[Effect::LoseLife {
                    amount: Amount::CountOf {
                        filter: &Filter::Any,
                        zone: ZoneSel::GraveyardOf(PlayerRel::EventPlayer)
                    },
                    target: PlayerRel::EventPlayer
                }]
            }]
        ),
    ],
);

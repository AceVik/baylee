//! Syrix, Carrier of the Flame as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::PHOENIX),
    Filter::ControlledByYou,
]);

static TRIGGER2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::PHOENIX),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::SYRIX_CARRIER_OF_THE_FLAME,
    oracle_id = "ec97bb0e-0dc8-4b9b-8762-2f1649cc9044",
    scryfall_id = "492d484b-9af6-4055-9893-627b56c69544",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING.union(KeywordSet::HASTE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Syrix, Carrier of the Flame",
        mana_cost = mana!("{2}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::PHOENIX],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer
            },
            &[
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::ForEachTarget {
                    effects: &[Effect::WithSecondTarget(&[
                        Effect::EventObjectDealsDamageEqualToPower {
                            target: TargetSpec::AnyTarget
                        }
                    ])]
                }
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))),
            second_targets = Some(TargetReq::one(TargetSpec::AnyTarget)),
            condition = Some(Condition::AmountAtLeast(
                Amount::LeftZoneThisTurn {
                    filter: &Filter::CREATURE,
                    from: ZoneRef::Graveyard,
                    owner_or_ctrl: PlayerRel::You
                },
                1
            ))
        ),
        triggered!(
            Trigger::Dies(&TRIGGER2),
            &[Effect::MayDo {
                effects: &[Effect::Play {
                    source: PlaySource::Subject(TargetSpec::ThisObject),
                    filter: &Filter::Any,
                    controller: PlayerRel::You,
                    count: PlayCount::One,
                    cost: PlayCostMode::Normal,
                    cast_only: false,
                    copy: false,
                    exile_instead_of_graveyard: false,
                    optional: true
                }]
            }],
            zone = TriggerZone::Graveyard
        ),
    ],
);

//! Teferi, Who Slows the Sunset before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static W29B1: Filter = Filter::Not(&Filter::ControlledByYou);

card!(
    index = index::TEFERI_WHO_SLOWS_THE_SUNSET,
    oracle_id = "98c389ed-b960-42e2-9c76-a062f77c9a78",
    scryfall_id = "ad2e18d4-986c-4a44-8f26-1b8689339cfb",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Teferi, Who Slows the Sunset",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::TEFERI],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[
                Effect::IfTargetMatches {
                    filter: &Filter::ControlledByYou,
                    then: &[Effect::UntapTarget]
                },
                Effect::WithSecondTarget(&[Effect::IfTargetMatches {
                    filter: &Filter::ControlledByYou,
                    then: &[Effect::UntapTarget]
                }]),
                Effect::WithThirdTarget(&[Effect::IfTargetMatches {
                    filter: &Filter::ControlledByYou,
                    then: &[Effect::UntapTarget]
                }]),
                Effect::IfTargetMatches {
                    filter: &W29B1,
                    then: &[Effect::TapTarget]
                },
                Effect::WithSecondTarget(&[Effect::IfTargetMatches {
                    filter: &W29B1,
                    then: &[Effect::TapTarget]
                }]),
                Effect::WithThirdTarget(&[Effect::IfTargetMatches {
                    filter: &W29B1,
                    then: &[Effect::TapTarget]
                }]),
                Effect::gain_life(2)
            ],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::ARTIFACT))),
            second_targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))),
            third_targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::LAND)))
        ),
        loyalty!(
            -2,
            &[Effect::LookAtTopPick {
                count: Amount::Fixed(3),
                pick: 1,
                random: false
            }]
        ),
        loyalty!(
            -7,
            &[Effect::CreateEmblem {
                abilities: &[
                    static_ability!(
                        Filter::ControlledByYou,
                        Modifier::UntapDuringUntapStep {
                            who: PlayerRel::EachOpponent
                        }
                    ),
                    triggered!(
                        Trigger::StepBegin {
                            step: StepKind::Draw,
                            whose: PlayerRel::Opponent
                        },
                        &[Effect::draw(1)],
                        zone = TriggerZone::Command
                    )
                ]
            }]
        ),
    ],
);

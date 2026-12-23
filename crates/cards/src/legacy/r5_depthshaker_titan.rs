//! Depthshaker Titan as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::ARTIFACT,
    Filter::NONCREATURE,
    Filter::ControlledByYou,
]);

card!(
    index = index::DEPTHSHAKER_TITAN,
    oracle_id = "23bf0648-7097-41df-a539-1d36ac42cf9c",
    scryfall_id = "972f3582-ad7c-4fe9-af29-90fa695a623f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Depthshaker Titan",
        mana_cost = mana!("{5}{R}{R}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::ROBOT],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::ModifyTargets {
                    modifier: Modifier::AddType(TypeSet::CREATURE),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::ModifyTargets {
                    modifier: Modifier::SetPT(3, 3),
                    duration: Duration::UntilEndOfTurn
                },
                Effect::AtNextEndStep {
                    effects: &[Effect::SacrificeEvent]
                }
            ],
            targets = Some(TargetReq::up_to(TargetSpec::Object(&TARGET1), 255))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::ARTIFACT, Filter::ControlledByYou]),
            Modifier::AddKeyword(
                KeywordSet::MELEE
                    .union(KeywordSet::TRAMPLE)
                    .union(KeywordSet::HASTE)
            )
        ),
    ],
);

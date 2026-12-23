//! Sanctum of All as rules revision 5 holds it: its "you may" was asked twice,
//! one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::HasSubtype(subtypes::enchantment::SHRINE);

static CHECK2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::enchantment::SHRINE),
    Filter::ControlledByYou,
]);

static TRIGGER_MULT3: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::enchantment::SHRINE),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::SANCTUM_OF_ALL,
    oracle_id = "63f60dfc-2bc4-411f-ae53-504156fe0102",
    scryfall_id = "ba91338c-1f6c-4b83-851f-98c3e9dea17b",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sanctum of All",
        mana_cost = mana!("{W}{U}{B}{R}{G}"),
        types = TypeSet::ENCHANTMENT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::enchantment::SHRINE],
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[Effect::MayDo {
                    effects: &[Effect::SearchLibraryOrGraveyard {
                        filter: &SEARCH1,
                        find: &Find::BATTLEFIELD
                    }]
                }]
            }]
        ),
        AbilityDef::Replacement(ReplacementRule::TriggerMultiplierMatching {
            source_filter: &TRIGGER_MULT3,
            cause: TriggerCause::Any,
            condition: Some(Condition::ControlCount(&CHECK2, 6))
        }),
    ],
);

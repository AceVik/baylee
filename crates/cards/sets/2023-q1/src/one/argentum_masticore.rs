//! Argentum Masticore — {5} — Artifact Creature — Phyrexian Masticore
//! Oracle: First strike, protection from multicolored
//! Oracle: At the beginning of your upkeep, sacrifice this creature unless you discard a card. When you discard a card this way, destroy target nonland permanent an opponent controls with mana value less than or equal to the mana value of the discarded card.
//! Set: ONE #222 — Phyrexia: All Will Be One | Scryfall ID: 9746e3ab-c0a6-46c1-a418-275b419962e4 | Oracle ID: 3ceee5c2-321c-49ec-ba49-1fac7f6ee2cc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NO_DEARER: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::ControlledByOpponent,
    Filter::CmcAtMostAmount(&Amount::EventManaValue),
]);

card!(
    index = index::ARGENTUM_MASTICORE,
    oracle_id = "3ceee5c2-321c-49ec-ba49-1fac7f6ee2cc",
    scryfall_id = "9746e3ab-c0a6-46c1-a418-275b419962e4",
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Argentum Masticore",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::MASTICORE],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ProtectionFrom(&Filter::And(&[
                Filter::Not(&Filter::IsColorless),
                Filter::Not(&Filter::Monocolored)
            ]))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::PlayerMayPayCostOr {
                    player: PlayerRel::You,
                    cost: &CostPart::Discard(&Filter::Any),
                    effect: &Effect::SacrificeSelf
                },
                Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::ThisWay(ThisWay::Discarded),
                    once: true,
                    condition: None,
                    targets: Some(TargetReq::one(TargetSpec::Object(&NO_DEARER))),
                    remember: TriggerRemember::None,
                    effects: &[Effect::destroy(TargetSpec::Object(&NO_DEARER))]
                }
            ]
        ),
    ],
);

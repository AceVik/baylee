//! Survey Mechan — {4} — Artifact Creature — Robot
//! Oracle: Flying
//! Oracle: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Oracle: {10}, Sacrifice this creature: It deals 3 damage to any target. Target player draws three cards and gains 3 life. This ability costs {X} less to activate, where X is the number of differently named lands you control.
//! Set: EOE #245 — Edge of Eternities | Scryfall ID: 9b4278ea-6cd8-45ad-b024-daf3dedd29e0 | Oracle ID: 53745903-de8f-42cf-a949-842e5831de30
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SURVEY_MECHAN,
    oracle_id = "53745903-de8f-42cf-a949-842e5831de30",
    scryfall_id = "9b4278ea-6cd8-45ad-b024-daf3dedd29e0",
    keywords = KeywordSet::FLYING.union(KeywordSet::HEXPROOF),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Survey Mechan",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::ROBOT],
        power = Some(1),
        toughness = Some(3)
    )],
    abilities = &[activated!(
        cost!("{10}", SacrificeSelf),
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(3),
                target: TargetSpec::AnyTarget
            },
            Effect::WithSecondTarget(&[
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(3),
                    who: PlayerRel::Chosen
                },
                Effect::GainLifeFor {
                    amount: Amount::Fixed(3),
                    who: PlayerRel::Chosen
                }
            ])
        ],
        target = Some(TargetSpec::AnyTarget),
        second_targets = Some(TargetReq::one(TargetSpec::AnyPlayer)),
        cost_reduction = Some(CostReduction::PerCount {
            amount: Amount::DistinctNames {
                zone: ZoneSel::Battlefield,
                filter: &Filter::YOUR_LAND
            },
            each: 1
        })
    )],
);

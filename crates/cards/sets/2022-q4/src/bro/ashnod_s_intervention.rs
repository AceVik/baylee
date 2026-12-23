//! Ashnod's Intervention — {B} — Instant
//! Oracle: Until end of turn, target creature gets +2/+0 and gains "When this creature dies or is put into exile from the battlefield, return it to its owner's hand."
//! Set: BRO #85 — The Brothers' War | Scryfall ID: bcf491db-d12b-4c58-9c05-085cac34a73e | Oracle ID: c1a7d108-8073-42a5-ade0-a0643d078268
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ASHNOD_S_INTERVENTION,
    oracle_id = "c1a7d108-8073-42a5-ade0-a0643d078268",
    scryfall_id = "bcf491db-d12b-4c58-9c05-085cac34a73e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ashnod's Intervention",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::ModifyTargets {
                modifier: Modifier::GrantTriggered {
                    trigger: Trigger::DiesOrExiled(&Filter::This),
                    effects: &[Effect::ReturnToHand {
                        target: TargetSpec::EventObject
                    }],
                    target: None
                },
                duration: Duration::UntilEndOfTurn
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);

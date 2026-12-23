//! Rakdos Headliner — {B}{R} — Creature — Devil
//! Oracle: Haste
//! Oracle: Echo—Discard a card. (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! Set: MH2 #210 — Modern Horizons 2 | Scryfall ID: aad6576b-605c-4007-a2a7-0d7550520d6d | Oracle ID: a8828c17-190b-4e64-a0f2-8d14c013d692
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RAKDOS_HEADLINER,
    oracle_id = "a8828c17-190b-4e64-a0f2-8d14c013d692",
    scryfall_id = "aad6576b-605c-4007-a2a7-0d7550520d6d",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rakdos Headliner",
        mana_cost = mana!("{B}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEVIL],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        // Echo—Discard a card (CR 702.30a).
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMayPayCostOr {
                player: PlayerRel::You,
                cost: &CostPart::Discard(&Filter::Any),
                effect: &Effect::SacrificeSelf
            }],
            condition = Some(Condition::SourceCameUnderYourControlSinceYourLastUpkeep)
        ),
    ],
);

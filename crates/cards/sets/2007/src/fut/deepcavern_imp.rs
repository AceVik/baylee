//! Deepcavern Imp — {2}{B} — Creature — Imp Rebel
//! Oracle: Flying, haste
//! Oracle: Echo—Discard a card. (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! Set: TSR #110 — Time Spiral Remastered | Scryfall ID: 13cfa5f3-495f-457b-ad44-bd2cf3414ce4 | Oracle ID: 1f295f2f-969a-4b82-98d1-7fe307ec83a7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DEEPCAVERN_IMP,
    oracle_id = "1f295f2f-969a-4b82-98d1-7fe307ec83a7",
    scryfall_id = "13cfa5f3-495f-457b-ad44-bd2cf3414ce4",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING.union(KeywordSet::HASTE),
    faces = &[face!(
        name = "Deepcavern Imp",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::IMP, subtypes::creature::REBEL],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        // Echo with a price that is no mana (CR 702.30a).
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

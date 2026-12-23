//! Waterbender's Restoration — {U}{U} — Instant — Lesson
//! Oracle: As an additional cost to cast this spell, waterbend {X}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
//! Oracle: Exile X target creatures you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step.
//! Set: TLE #99 — Avatar: The Last Airbender Eternal | Scryfall ID: fe68e08e-8d84-4f87-b2e9-b552788d78e7 | Oracle ID: 285046f6-b3c4-4eb7-8712-9dffebabc762
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WATERBENDER_S_RESTORATION,
    oracle_id = "285046f6-b3c4-4eb7-8712-9dffebabc762",
    scryfall_id = "fe68e08e-8d84-4f87-b2e9-b552788d78e7",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Waterbender's Restoration",
        mana_cost = mana!("{U}{U}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::LESSON],
        mandatory_additional_costs = &[CostPart::WaterbendX]
    )],
    abilities = &[spell!(
        &[Effect::ExileAndReturnAtEndStep],
        targets = Some(TargetReq::x_targets(TargetSpec::Object(
            &Filter::YOUR_CREATURE
        )))
    )],
);

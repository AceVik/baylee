//! Firestorm — {R} — Instant
//! Oracle: As an additional cost to cast this spell, discard X cards.
//! Oracle: Firestorm deals X damage to each of X targets.
//! Set: WTH #101 — Weatherlight | Scryfall ID: e674aa8a-668a-4345-95ee-73a0b87bbcb1 | Oracle ID: 157813c8-af83-41b5-9ffb-4abd167c1bfc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FIRESTORM,
    oracle_id = "157813c8-af83-41b5-9ffb-4abd167c1bfc",
    scryfall_id = "e674aa8a-668a-4345-95ee-73a0b87bbcb1",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Firestorm",
        mana_cost = mana!("{R}"),
        types = TypeSet::INSTANT,
        mandatory_additional_costs = &[CostPart::DiscardX(&Filter::Any)],
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::X,
            target: TargetSpec::AnyTarget
        }],
        targets = Some(TargetReq::x_targets(TargetSpec::AnyTarget))
    ),],
);

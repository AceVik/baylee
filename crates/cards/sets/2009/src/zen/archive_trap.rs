//! Archive Trap — {3}{U}{U} — Instant — Trap
//! Oracle: If an opponent searched their library this turn, you may pay {0} rather than pay this spell's mana cost.
//! Oracle: Target opponent mills thirteen cards.
//! Set: ZEN #41 — Zendikar | Scryfall ID: 67bb2ca9-32b8-442d-b6a0-d624a87f5af8 | Oracle ID: d412b175-2365-4b2c-a8f5-3e4e9d06280d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ARCHIVE_TRAP,
    oracle_id = "d412b175-2365-4b2c-a8f5-3e4e9d06280d",
    scryfall_id = "67bb2ca9-32b8-442d-b6a0-d624a87f5af8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Archive Trap",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::TRAP],
        alternative_costs = &[AlternativeCost {
            cost: cost!("{0}"),
            condition: AltCondition::If(&Condition::AmountAtLeast(
                Amount::TimesDoneThisTurn(PlayerRel::EachOpponent, &[TurnDeed::SearchOwnLibrary]),
                1
            ))
        }],
    ),],
    abilities = &[spell!(
        &[Effect::Mill {
            amount: Amount::Fixed(13),
            target: PlayerRel::TargetPlayerOrController
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);

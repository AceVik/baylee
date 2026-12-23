//! Psychic Transfer — {4}{U} — Sorcery
//! Oracle: If the difference between your life total and target player's life total is 5 or less, exchange life totals with that player.
//! Set: S99 #46 — Starter 1999 | Scryfall ID: ac6d7d5a-697b-4251-bc18-4dcfe0aa5cc6 | Oracle ID: 5554d422-6513-4c7e-866d-9d5f0403fc80
// IMPLEMENTED — written by hand from the Oracle text.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

static MINE: Amount = Amount::LifeTotal(PlayerRel::You);

static THEIRS: Amount = Amount::LifeTotal(PlayerRel::Chosen);

static WITHIN_FIVE: Condition = Condition::All(&[
    Condition::AmountCompare {
        left: &Amount::Difference {
            left: &MINE,
            right: &THEIRS,
        },
        op: AmountCmp::AtMost,
        right: &Amount::Fixed(5),
    },
    Condition::AmountCompare {
        left: &Amount::Difference {
            left: &THEIRS,
            right: &MINE,
        },
        op: AmountCmp::AtMost,
        right: &Amount::Fixed(5),
    },
]);

card!(
    index = index::PSYCHIC_TRANSFER,
    oracle_id = "5554d422-6513-4c7e-866d-9d5f0403fc80",
    scryfall_id = "ac6d7d5a-697b-4251-bc18-4dcfe0aa5cc6",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Psychic Transfer",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::IfCondition {
            condition: WITHIN_FIVE,
            then: &[Effect::ExchangeLifeTotals {
                with: PlayerRel::Chosen
            }],
            otherwise: &[]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);

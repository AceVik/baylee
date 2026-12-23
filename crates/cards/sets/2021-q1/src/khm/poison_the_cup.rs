//! Poison the Cup — {1}{B}{B} — Instant
//! Oracle: Destroy target creature. If this spell was foretold, scry 2.
//! Oracle: Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
//! Set: KHM #103 — Kaldheim | Scryfall ID: 7fb94456-5266-47db-b514-a0e17e34b771 | Oracle ID: 58020778-554c-4af6-8484-0b90f64bc5d9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::POISON_THE_CUP,
    oracle_id = "58020778-554c-4af6-8484-0b90f64bc5d9",
    scryfall_id = "7fb94456-5266-47db-b514-a0e17e34b771",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Poison the Cup",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::INSTANT,
        foretell = Some(mana!("{1}{B}")),
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
            Effect::IfCondition {
                condition: Condition::WasForetold,
                then: &[Effect::scry(2)],
                otherwise: &[]
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);

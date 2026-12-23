//! Cut Short — {2}{W} — Instant
//! Oracle: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
//! Oracle: Destroy target planeswalker that was activated this turn or tapped creature.
//! Set: MOM #10 — March of the Machine | Scryfall ID: b0a45d4d-d16a-43c6-843c-916d4629aae1 | Oracle ID: 428d131c-b0fa-4e96-9c02-e2e6714357b9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Target planeswalker that was activated this turn or tapped creature."
static USED: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasType(TypeSet::PLANESWALKER),
        Filter::Did(Deed::LoyaltyActivated, Since::ThisTurn),
    ]),
    Filter::And(&[Filter::CREATURE, Filter::Tapped]),
]);

card!(
    index = index::CUT_SHORT,
    oracle_id = "428d131c-b0fa-4e96-9c02-e2e6714357b9",
    scryfall_id = "b0a45d4d-d16a-43c6-843c-916d4629aae1",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cut Short",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
        convoke = true,
    ),],
    abilities = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&USED))],
        targets = Some(TargetReq::one(TargetSpec::Object(&USED)))
    ),],
);

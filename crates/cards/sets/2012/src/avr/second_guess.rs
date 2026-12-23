//! Second Guess — {1}{U} — Instant
//! Oracle: Counter target spell that's the second spell cast this turn.
//! Set: AVR #74 — Avacyn Restored | Scryfall ID: 0d22d093-8e89-4d54-ac04-14c8759de3ea | Oracle ID: b036eac6-60db-48ca-b6e1-b42afac959bd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static THE_SECOND: Filter = Filter::Is(Trait::SpellOfTurn {
    n: 2,
    by_anyone: true,
});

card!(
    index = index::SECOND_GUESS,
    oracle_id = "b036eac6-60db-48ca-b6e1-b42afac959bd",
    scryfall_id = "0d22d093-8e89-4d54-ac04-14c8759de3ea",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Second Guess",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::CounterTargetSpell],
        targets = Some(TargetReq::one(TargetSpec::Spell(&THE_SECOND)))
    ),],
);

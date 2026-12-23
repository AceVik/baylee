//! Pursuit of Knowledge as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PURSUIT_OF_KNOWLEDGE,
    oracle_id = "7f5124a4-9ffd-475a-8b77-3ff59a9871a1",
    scryfall_id = "eaa577b1-2604-4065-a973-166521682a86",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "replacing card draws with putting a study counter on this enchantment is not supported; implements the activated ability to remove three study counters and sacrifice this enchantment to draw seven cards",
    ),
    faces = &[face!(
        name = "Pursuit of Knowledge",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!(
            RemoveCounterSelf {
                kind: counters::STUDY,
                n: 3
            },
            SacrificeSelf
        ),
        &[Effect::draw(7)],
    ),],
);

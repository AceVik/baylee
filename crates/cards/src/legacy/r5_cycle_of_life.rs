//! Cycle of Life as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CYCLE_OF_LIFE,
    oracle_id = "5941374b-eeb8-4d0e-9367-f7f0f8b79739",
    scryfall_id = "49b53861-97aa-4fff-9526-7d496d1717a4",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Cycle of Life",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

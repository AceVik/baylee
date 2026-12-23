//! Justice as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::JUSTICE,
    oracle_id = "0586fdc7-3025-4040-8eaf-f8a57a21aff0",
    scryfall_id = "bb11e16f-edf5-4e0e-862b-b055fd800682",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Justice",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

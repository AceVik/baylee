//! Volrath's Laboratory as rules revision 5 holds it: a stub. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::VOLRATH_S_LABORATORY,
    oracle_id = "f2a6e26c-6bd6-4fca-ba9f-d52d01fc03ef",
    scryfall_id = "aa9b2bbd-0458-4ee8-8992-843169c2b137",
    faces = &[face!(
        name = "Volrath's Laboratory",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

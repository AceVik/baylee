//! Helm of Obedience as rules revision 5 holds it: a stub. Fixed in revision
//! 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HELM_OF_OBEDIENCE,
    oracle_id = "16cadebf-c484-41f8-9e38-5c2c528f5b54",
    scryfall_id = "ec837c3e-a66f-43c0-adb4-4eefe7888cac",
    faces = &[face!(
        name = "Helm of Obedience",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

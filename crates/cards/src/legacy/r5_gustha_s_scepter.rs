//! Gustha's Scepter as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GUSTHA_S_SCEPTER,
    oracle_id = "120e9013-b07b-49d9-8b86-f6c26315581d",
    scryfall_id = "7d4f3248-2b3f-42b3-9a9f-77309bb46c34",
    faces = &[face!(
        name = "Gustha's Scepter",
        mana_cost = mana!("{0}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

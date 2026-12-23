//! Stabilizer as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::STABILIZER,
    oracle_id = "856c79ae-feab-4df9-8269-fffee7a44193",
    scryfall_id = "b72dbe81-96d0-4b0d-97a7-c59345f081e8",
    faces = &[face!(
        name = "Stabilizer",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

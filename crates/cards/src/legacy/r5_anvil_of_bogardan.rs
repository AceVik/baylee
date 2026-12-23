//! Anvil of Bogardan as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ANVIL_OF_BOGARDAN,
    oracle_id = "9deb2a0b-f40c-4d13-8321-41dc41448d24",
    scryfall_id = "7ff965dd-54b4-4f21-a52f-81c0dd1e691e",
    faces = &[face!(
        name = "Anvil of Bogardan",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

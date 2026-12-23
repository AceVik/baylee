//! Storm Cauldron as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::STORM_CAULDRON,
    oracle_id = "5a51b168-02d1-4eb4-8ccc-614ab6f6cffa",
    scryfall_id = "0bb5bdd3-6ecd-49cd-bfa2-e7da1ee85d88",
    faces = &[face!(
        name = "Storm Cauldron",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

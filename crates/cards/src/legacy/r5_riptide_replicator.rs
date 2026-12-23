//! Riptide Replicator as rules revision 5 holds it: a stub. Fixed in revision
//! 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RIPTIDE_REPLICATOR,
    oracle_id = "f526ce8a-27f5-4785-aed3-944b080c9c1a",
    scryfall_id = "41bb314f-237a-43fc-95c8-b26188dc4476",
    faces = &[face!(
        name = "Riptide Replicator",
        mana_cost = mana!("{X}{4}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

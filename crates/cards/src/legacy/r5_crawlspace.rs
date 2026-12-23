//! Crawlspace as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CRAWLSPACE,
    oracle_id = "2296370c-fe34-4df6-92a5-260f1634bede",
    scryfall_id = "5b8e092a-610d-4cea-bb92-65e01954b5c4",
    faces = &[face!(
        name = "Crawlspace",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

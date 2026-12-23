//! Portcullis as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PORTCULLIS,
    oracle_id = "6230c179-0263-4fa4-b0ff-f2cb621de147",
    scryfall_id = "a4de4af2-fa75-4a87-b0e1-0117727917a5",
    faces = &[face!(
        name = "Portcullis",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
);

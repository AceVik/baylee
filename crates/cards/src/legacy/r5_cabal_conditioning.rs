//! Cabal Conditioning as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CABAL_CONDITIONING,
    oracle_id = "37a04d5a-9272-42bd-b448-c658375bbbc3",
    scryfall_id = "eb81c6e6-fded-4cd3-a6fa-486419a5408a",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Cabal Conditioning",
        mana_cost = mana!("{6}{B}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

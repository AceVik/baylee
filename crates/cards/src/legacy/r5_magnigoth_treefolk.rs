//! Magnigoth Treefolk as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MAGNIGOTH_TREEFOLK,
    oracle_id = "b153e4c4-6557-43a6-8404-e4450f879945",
    scryfall_id = "90c2869b-43cf-4d5e-8a54-9ae200f5bff9",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Magnigoth Treefolk",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::TREEFOLK],
        power = Some(2),
        toughness = Some(6),
    ),],
);

//! Scouting Trek as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SCOUTING_TREK,
    oracle_id = "929c231a-12d9-4f1a-9849-64a8b5a65f20",
    scryfall_id = "1b882e68-5c03-4ec6-9982-8c3b09847969",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Scouting Trek",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

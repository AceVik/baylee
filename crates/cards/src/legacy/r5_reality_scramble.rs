//! Reality Scramble as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REALITY_SCRAMBLE,
    oracle_id = "afad2e76-4b53-4884-8f96-ba68b0808990",
    scryfall_id = "34337c23-5dad-4ea3-84e9-aae7e34b2b17",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Reality Scramble",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
);

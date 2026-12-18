//! Tayam, Luminous Enigma as rules revision 2 holds it: the stub, with no
//! ability. The reader reads the card in full since the full run of 17.12.2026.
//! Fixed in revision 3 (`COMPAT(rules_revision 3)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TAYAM_LUMINOUS_ENIGMA,
    oracle_id = "84be8354-0bfa-4df1-868a-13197bd49191",
    scryfall_id = "05b837a2-5773-4340-87f9-b4d6a43deb27",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    faces = &[face!(
        name = "Tayam, Luminous Enigma",
        mana_cost = mana!("{1}{W}{B}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::NIGHTMARE, subtypes::creature::BEAST],
        power = Some(3),
        toughness = Some(3),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.

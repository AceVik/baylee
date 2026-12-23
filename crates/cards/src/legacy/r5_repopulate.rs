//! Repopulate as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REPOPULATE,
    oracle_id = "3a225d39-c1f8-4ab0-98ec-dad63bf268db",
    scryfall_id = "aac77869-97bc-4976-9ee0-3d60e162b78a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "cycling {2}; shuffling only creature cards from the targeted graveyard into its library is unsupported"
    ),
    faces = &[face!(
        name = "Repopulate",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::INSTANT,
    ),],
    // NOT SUPPORTED: shuffle all creature cards from target player's graveyard into their library.
    abilities = &[activated!(
        cost!("{2}", DiscardSelf),
        &[Effect::draw(1)],
        zone = ActivationZone::Hand
    )],
);

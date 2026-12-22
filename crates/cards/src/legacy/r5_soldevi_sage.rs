//! Soldevi Sage as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOLDEVI_SAGE,
    oracle_id = "1f612df3-53b6-4317-9d63-1f903ee3f0c4",
    scryfall_id = "268c3726-0e2d-40df-811d-2cdf6b328ea3",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Soldevi Sage",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    coverage = Coverage::Partial(
        "\"Draw three cards, then discard one of them\" cannot name the discard among the cards drawn this way: the only discard effect takes any card from the hand, which is more than printed; Soldevi Sage enters as a 1/1 with no abilities."
    ),
);

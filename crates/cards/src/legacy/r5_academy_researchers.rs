//! Academy Researchers as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ACADEMY_RESEARCHERS,
    oracle_id = "df2d2c52-475b-4057-9cf8-7886700f0fae",
    scryfall_id = "b62ca800-ec24-476e-b56f-834eef9622a9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Partial(
        "Enters-the-battlefield trigger putting an Aura card from your hand onto the battlefield attached to Academy Researchers is not supported by the DSL; enters as a 2/2 Human Wizard.",
    ),
    faces = &[face!(
        name = "Academy Researchers",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(2),
    ),],
);

//! Zuberi, Golden Feather as rules revision 5 holds it: it takes in objects
//! with the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ZUBERI_GOLDEN_FEATHER,
    oracle_id = "5a43b164-61a4-4dcb-9397-45356ad4260e",
    scryfall_id = "c1b24a80-b5e1-484f-9e21-886cb6b5db48",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Zuberi, Golden Feather",
        mana_cost = mana!("{4}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::GRIFFIN],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::HasSubtype(subtypes::creature::GRIFFIN),
            Filter::Another
        ]),
        Modifier::ModifyPT(1, 1)
    ),],
);

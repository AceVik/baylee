//! Hired Giant as rules revision 9 holds it: the players are asked and search
//! one after the other. Fixed in revision 10 (`COMPAT(rules_revision 10)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HIRED_GIANT,
    oracle_id = "79c9a963-a428-45f1-a647-5a91ef64286e",
    scryfall_id = "dc33920a-f05c-46fa-b94b-278af0022b78",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hired Giant",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GIANT],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::ForEachPlayer {
            players: PlayerRel::EachOtherPlayer,
            effects: &[Effect::MayDoFor {
                player: PlayerRel::EventPlayer,
                effects: &[Effect::SearchLibraryOf {
                    library: PlayerRel::EventPlayer,
                    owner_searches: true,
                    filter: &Filter::LAND,
                    mana_value: None,
                    finds: &[Find::BATTLEFIELD],
                    optional: false
                }]
            }]
        }]
    ),],
);

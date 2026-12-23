//! Borderland Explorer as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BORDERLAND_EXPLORER,
    oracle_id = "65bc4f8a-3226-4648-862b-3f62736ff1ae",
    scryfall_id = "b89b4fc3-19eb-436b-9ce9-5c71d96ea9b1",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Borderland Explorer",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::SCOUT],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::ForEachPlayer {
            players: PlayerRel::EachPlayer,
            effects: &[Effect::PlayerMayPayCostThen {
                player: PlayerRel::EventPlayer,
                cost: &CostPart::Discard(&Filter::Any),
                effect: &Effect::SearchLibraryOf {
                    library: PlayerRel::EventPlayer,
                    owner_searches: true,
                    filter: &Filter::BASIC_LAND,
                    mana_value: None,
                    finds: &[Find::HAND],
                    optional: true,
                },
            }]
        }]
    ),],
);

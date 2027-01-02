//! Killian, Ink Duelist as rules revision 9 holds it: a creature card in a
//! graveyard counts as a targeted creature. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KILLIAN_INK_DUELIST,
    oracle_id = "e233cb5b-7237-4271-8157-9179cc897b6c",
    scryfall_id = "9f51c115-dc9b-40a4-849d-3fc0c26e5a39",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::LIFELINK.union(KeywordSet::MENACE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Killian, Ink Duelist",
        mana_cost = mana!("{W}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARLOCK],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[static_ability!(
        Filter::Any,
        Modifier::ReduceCostIfTargets {
            who: PlayerRel::You,
            spell_filter: &Filter::Any,
            target_filter: &Filter::CREATURE,
            reduction: mana!("{2}"),
            abilities: false
        }
    ),],
);

//! Deadeye Tracker as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DEADEYE_TRACKER,
    oracle_id = "26184baf-5d48-4919-8df2-c98ac460b78f",
    scryfall_id = "848902db-7a10-4754-b50a-57a9e845705a",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Deadeye Tracker",
        mana_cost = mana!("{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::PIRATE],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{1}{B}", TapSelf),
        &[
            Effect::exile(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::Opponent
            )),
            Effect::Explore {
                target: TargetSpec::ThisObject
            }
        ],
        targets = Some(TargetReq::exactly(
            TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::Opponent),
            2
        ))
    ),],
);

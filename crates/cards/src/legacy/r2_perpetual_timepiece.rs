//! Perpetual Timepiece as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PERPETUAL_TIMEPIECE,
    oracle_id = "17b4778b-82b1-4845-ad08-00f3ff66877b",
    scryfall_id = "6edbedf9-273f-4d7f-80a2-705858bd4d6d",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Perpetual Timepiece",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        activated!(
            Cost::TAP,
            &[Effect::Mill {
                amount: Amount::Fixed(2),
                target: PlayerRel::You
            }]
        ),
        activated!(
            cost!("{2}", ExileSelf),
            &[Effect::ShuffleTargetsIntoOwnersLibraries],
            targets = Some(TargetReq::up_to(
                TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You),
                255
            ))
        ),
    ],
);

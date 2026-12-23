//! Wand of Vertebrae as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WAND_OF_VERTEBRAE,
    oracle_id = "dbf7d799-98c9-4dc6-a58c-258bd9c19425",
    scryfall_id = "87f208bc-e4dc-4d3a-8906-dccde3cc251b",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Wand of Vertebrae",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        activated!(
            Cost::TAP,
            &[Effect::Mill {
                amount: Amount::Fixed(1),
                target: PlayerRel::You
            }]
        ),
        activated!(
            cost!("{2}", TapSelf, ExileSelf),
            &[Effect::ShuffleTargetsIntoOwnersLibraries],
            targets = Some(TargetReq::up_to(
                TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You),
                5
            ))
        ),
    ],
);

//! Grindstone as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::GRINDSTONE,
    oracle_id = "97560adc-814e-450c-9ca7-f9364e910a0b",
    scryfall_id = "0f15505d-b32f-4b71-8b99-f27bc964c5a8",
    coverage = Coverage::Partial(
        "Pays {3}, {T} for target player to mill two cards; repeating the process when two milled cards share a color is not yet modeled."
    ),
    faces = &[face!(
        name = "Grindstone",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!("{3}", TapSelf),
        &[Effect::Mill {
            amount: Amount::Fixed(2),
            target: PlayerRel::Chosen,
        }],
        target = Some(TargetSpec::AnyPlayer),
    )],
);

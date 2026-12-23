//! Arena as rules revision 5 holds it: the opponent who
//! chooses could name a creature another opponent controls.
//! Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ARENA,
    oracle_id = "12326d23-1fb5-4084-a23a-d6e2c90ea36c",
    scryfall_id = "e5b7afa9-e07a-4a84-a41f-7a8bc5c1d274",
    coverage = Coverage::Implemented,
    faces = &[face!(name = "Arena", types = TypeSet::LAND,),],
    abilities = &[activated!(
        cost!("{3}", TapSelf),
        &[
            Effect::TapTarget,
            Effect::TapTargetSlot(TargetSlot::Second),
            Effect::Fight {
                fighter: TargetSlot::First,
                foe: TargetSlot::Second,
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
        second_targets = Some(
            TargetReq::one(TargetSpec::Object(&Filter::OPPONENT_CREATURE)).chosen_by_opponent()
        ),
    ),],
);

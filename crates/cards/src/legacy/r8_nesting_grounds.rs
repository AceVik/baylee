//! Nesting Grounds as rules revision 8 holds it: The same permanent could be
//! chosen for both targets. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::NESTING_GROUNDS,
    oracle_id = "d27bb97d-286b-4947-8d7b-443e4df93319",
    scryfall_id = "c25ad164-4076-496d-833c-d607391b1ac8",
    faces = &[face!(name = "Nesting Grounds", types = TypeSet::LAND,),],
    coverage = Coverage::Implemented,
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 1)]),
        activated!(
            cost!("{1}", TapSelf),
            &[Effect::MoveCounter {
                from: TargetSlot::First,
                to: TargetSlot::Second,
                kind: None
            }],
            target = Some(TargetSpec::Object(&Filter::ControlledByYou)),
            second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
            timing = ActivationTiming::SorcerySpeed
        ),
    ],
);

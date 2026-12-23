//! Tidal Bore as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TIDAL_BORE,
    oracle_id = "513ad32a-2887-4825-adad-86a87cf1d2cb",
    scryfall_id = "f68fd547-59fb-41e6-be55-1ec17fe2840b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Partial("alternate return-an-Island cost not supported"),
    faces = &[face!(
        name = "Tidal Bore",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::MayDo {
            effects: &[Effect::ToggleTapTarget],
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),],
);

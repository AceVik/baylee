//! Sowing Salt as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SOWING_SALT,
    oracle_id = "131d2b70-959d-4814-b0c8-38031f141718",
    scryfall_id = "bd243ce5-152b-4d9c-991e-be56b6731d99",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Partial(
        "exiles target nonbasic land; searching its controller's graveyard, hand, and library for all cards with the same name and exiling them is not in Effect"
    ),
    faces = &[face!(
        name = "Sowing Salt",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::exile(TargetSpec::Object(&Filter::NONBASIC_LAND))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::NONBASIC_LAND))),
    )],
);

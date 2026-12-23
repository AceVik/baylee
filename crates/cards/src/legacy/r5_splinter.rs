//! Splinter as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SPLINTER,
    oracle_id = "90f01e9f-68f1-4e41-97dc-8de990a91504",
    scryfall_id = "5bcc210b-e37e-463c-8fd4-83e5113429a9",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "exiles target artifact; searching its controller's graveyard, hand, and library for all cards with the same name and exiling them is not in Effect"
    ),
    faces = &[face!(
        name = "Splinter",
        mana_cost = mana!("{2}{G}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::exile(TargetSpec::Object(&Filter::ARTIFACT))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT))),
    )],
);

//! Scour as rules revision 5 holds it: played in part, with a printed sentence
//! missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays
//! with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SCOUR,
    oracle_id = "f18622da-81f3-4854-a1bb-8d658751d8db",
    scryfall_id = "a9cac762-7482-471f-b4de-e0cb6da5451c",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "exiles target enchantment; searching its controller's graveyard, hand, and library for all cards with the same name and exiling them is not in Effect"
    ),
    faces = &[face!(
        name = "Scour",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::exile(TargetSpec::Object(&Filter::ENCHANTMENT))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ENCHANTMENT))),
    )],
);

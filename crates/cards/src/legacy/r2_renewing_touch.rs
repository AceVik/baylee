//! Renewing Touch as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RENEWING_TOUCH,
    oracle_id = "1bd5fd97-f898-4e17-9e8f-5fa93b9eef71",
    scryfall_id = "6b038fbf-d8cc-48c2-a2b6-893c4b5c5f05",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Renewing Touch",
        mana_cost = mana!("{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::ShuffleTargetsIntoOwnersLibraries],
        targets = Some(TargetReq::up_to(
            TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
            255
        ))
    ),],
);

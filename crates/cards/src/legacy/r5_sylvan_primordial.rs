//! Sylvan Primordial as rules revision 5 holds it: from revision 6 the number
//! of Forests is what was destroyed this way, read from the destruction
//! itself (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH2: Filter = Filter::HasSubtype(subtypes::land::FOREST);

card!(
    index = index::SYLVAN_PRIMORDIAL,
    oracle_id = "52b88034-bf0f-4d29-b776-40ce421f1107",
    scryfall_id = "0483c869-38dc-4b0b-82f3-dd08a1ab985f",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::REACH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sylvan Primordial",
        mana_cost = mana!("{5}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(6),
        toughness = Some(8),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CaptureAffected {
            first: &[Effect::destroy(TargetSpec::ObjectOfEachOpponent(
                &Filter::NONCREATURE
            ))],
            then: &[Effect::SearchLibraryUpTo {
                filter: &SEARCH2,
                count: Amount::RememberedCount,
                find: &Find::BATTLEFIELD_TAPPED
            }]
        }],
        targets = Some(TargetReq::up_to(
            TargetSpec::ObjectOfEachOpponent(&Filter::NONCREATURE),
            255
        ))
    ),],
);

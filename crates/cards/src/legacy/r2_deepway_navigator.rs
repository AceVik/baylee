//! Deepway Navigator as rules revision 2 holds it: the definition read from the
//! Card-Forge script before upstream corrected it (Card-Forge bf2e330ee54 to
//! 2e249914d01, full run of 17.12.2026). Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static UNTAP_ALL1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::MERFOLK),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::DEEPWAY_NAVIGATOR,
    oracle_id = "812df594-75af-494f-be09-5f9633aca46a",
    scryfall_id = "d988e28b-fa60-4b60-8229-7a15932c784b",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Deepway Navigator",
        mana_cost = mana!("{W}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::UntapAll {
                filter: &UNTAP_ALL1
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::MERFOLK),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 0),
            condition = Some(Condition::AttackedWithAtLeast(3))
        ),
    ],
);

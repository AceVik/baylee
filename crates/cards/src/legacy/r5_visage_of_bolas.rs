//! Visage of Bolas as rules revision 5 holds it: its "you may" was asked twice,
//! one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static SEARCH1: Filter = Filter::Named("Nicol Bolas, the Deceiver");

card!(
    index = index::VISAGE_OF_BOLAS,
    oracle_id = "21bb3c03-c1c0-40ec-8df4-8d0054c3742b",
    scryfall_id = "f29bbfe2-d59f-4361-8ea4-6a8d1b909769",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Visage of Bolas",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::MayDo {
                    effects: &[Effect::SearchLibraryOrGraveyard {
                        filter: &SEARCH1,
                        find: &Find::HAND
                    }]
                }]
            }]
        ),
        mana_ability!(&[Effect::mana_choice(&[
            ManaColor::Blue,
            ManaColor::Black,
            ManaColor::Red
        ])]),
    ],
);

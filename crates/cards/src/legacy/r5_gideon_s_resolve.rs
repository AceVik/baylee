//! Gideon's Resolve as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static SEARCH1: Filter = Filter::Named("Gideon, Martial Paragon");

card!(
    index = index::GIDEON_S_RESOLVE,
    oracle_id = "71c5718f-580d-4993-8492-81b7a557d10c",
    scryfall_id = "a30b8c40-39ac-423f-b7da-845a16cd1b63",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gideon's Resolve",
        mana_cost = mana!("{4}{W}"),
        types = TypeSet::ENCHANTMENT,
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
        static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(1, 1)),
    ],
);

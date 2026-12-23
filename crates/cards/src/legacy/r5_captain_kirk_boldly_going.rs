//! Captain Kirk, Boldly Going as rules revision 5 holds it: the search is offered,
//! though the card says "search" and not "you may search". Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Or(&[
    Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]),
    Filter::And(&[Filter::OwnedByYou, Filter::Named("Starship Enterprise")]),
]);

card!(
    index = index::CAPTAIN_KIRK_BOLDLY_GOING,
    oracle_id = "5228fffe-6347-4177-bccb-b15621c7159c",
    scryfall_id = "6b5d9bd2-cc78-4c30-b6ee-65b76c60a588",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Captain Kirk, Boldly Going",
        mana_cost = mana!("{1}{G}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::OFFICER],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::artifact::SPACECRAFT),
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(3, 3)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::SearchLibraryOrGraveyard {
                    filter: &SEARCH1,
                    find: &Find::HAND
                }]
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::SearchLibraryOrGraveyard {
                    filter: &SEARCH1,
                    find: &Find::HAND
                }]
            }]
        ),
    ],
);

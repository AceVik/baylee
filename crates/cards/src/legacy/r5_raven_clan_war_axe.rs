//! Raven Clan War-Axe as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Named("Eivor, Battle-Ready");

card!(
    index = index::RAVEN_CLAN_WAR_AXE,
    oracle_id = "d306de95-a80e-4e85-b7d2-36c6ea769b15",
    scryfall_id = "01de51d1-bbea-407c-b19e-dfef7fce1510",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Raven Clan War-Axe",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{2}")),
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
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(2, 0)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::TRAMPLE)
        ),
    ],
);

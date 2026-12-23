//! Tale of Momo as rules revision 5 holds it: the search is offered,
//! though the card says "search" and not "you may search". Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::ALLY),
]);

card!(
    index = index::TALE_OF_MOMO,
    oracle_id = "728157a3-fcd4-4295-85ff-1162dbb64f8a",
    scryfall_id = "334d02cb-3a9c-4f1b-b6da-5ac4b1bef471",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Tale of Momo",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::SpellsCostLess(2),
            zone = ZoneRef::Stack,
            condition = Some(Condition::AmountAtLeast(
                Amount::LeftZoneThisTurn {
                    filter: &Filter::CREATURE,
                    from: ZoneRef::Battlefield,
                    owner_or_ctrl: PlayerRel::You
                },
                1
            ))
        ),
        spell!(&[Effect::MayDo {
            effects: &[Effect::SearchLibraryOrGraveyard {
                filter: &SEARCH1,
                find: &Find::HAND
            }]
        }]),
    ],
);

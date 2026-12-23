//! Sage of the Falls as rules revision 5 holds it: its "you may" was asked
//! twice, one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::CREATURE,
        Filter::Not(&Filter::HasSubtype(subtypes::creature::HUMAN)),
        Filter::Another,
        Filter::ControlledByYou,
    ]),
]);

card!(
    index = index::SAGE_OF_THE_FALLS,
    oracle_id = "852621bf-9ab7-4027-89fb-b438e4080684",
    scryfall_id = "274e3aa4-4b46-4daa-a7a8-400a20c59435",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sage of the Falls",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::MayDo {
                effects: &[
                    Effect::draw(1),
                    Effect::DiscardForPlayers {
                        who: PlayerRel::You,
                        count: 1
                    }
                ]
            }]
        }]
    ),],
);

//! Oracle of Tragedy as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::CmcAtLeast(3);

card!(
    index = index::ORACLE_OF_TRAGEDY,
    oracle_id = "f88e1616-a7c7-4122-b626-bfa799cccaa4",
    scryfall_id = "e1d2aa39-b876-4136-8e16-5272a8083235",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Oracle of Tragedy",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        modal_triggered!(
            Trigger::ETB,
            &[
                mode!(&[
                    Effect::draw(1),
                    Effect::DiscardForPlayers {
                        who: PlayerRel::You,
                        count: 1
                    }
                ]),
                mode!(
                    &[Effect::ShuffleTargetsIntoOwnersLibraries],
                    targets = Some(TargetReq::up_to(
                        TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You),
                        4
                    ))
                )
            ]
        ),
        modal_triggered!(
            Trigger::Dies(&Filter::This),
            &[
                mode!(&[
                    Effect::draw(1),
                    Effect::DiscardForPlayers {
                        who: PlayerRel::You,
                        count: 1
                    }
                ]),
                mode!(
                    &[Effect::ShuffleTargetsIntoOwnersLibraries],
                    targets = Some(TargetReq::up_to(
                        TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You),
                        4
                    ))
                )
            ]
        ),
    ],
);

//! The Bath Song as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THE_BATH_SONG,
    oracle_id = "bc475376-54eb-4846-9cfc-5fa2e7908905",
    scryfall_id = "fb11c04f-6f17-4da4-bbf6-0bd09de6e544",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "The Bath Song",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapters!(
            &[1, 2],
            &[
                Effect::draw(2),
                Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 1
                }
            ]
        ),
        chapter!(
            3,
            &[
                Effect::ShuffleTargetsIntoOwnersLibraries,
                Effect::mana(ManaColor::Blue, 2)
            ],
            targets = Some(TargetReq::up_to(
                TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You),
                255
            ))
        ),
    ],
);

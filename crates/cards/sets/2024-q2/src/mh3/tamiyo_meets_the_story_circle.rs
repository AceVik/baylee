//! Tamiyo Meets the Story Circle — {1}{U} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! Oracle: I — Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -2/-0 until end of turn.
//! Oracle: II — Discard any number of cards, then investigate twice for each card discarded this way.
//! Oracle: III — Shuffle up to three target cards from your graveyard into your library.
//! Set: MH3 #72 — Modern Horizons 3 | Scryfall ID: ee66a06e-a461-46af-a318-550bc35de5d0 | Oracle ID: d53d5d03-b180-4bdb-8801-260f8a75644d
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TAMIYO_MEETS_THE_STORY_CIRCLE,
    oracle_id = "d53d5d03-b180-4bdb-8801-260f8a75644d",
    scryfall_id = "ee66a06e-a461-46af-a318-550bc35de5d0",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tamiyo Meets the Story Circle",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[
                Effect::WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn {
                    effects: &[Effect::ModifyEvent {
                        modifier: Modifier::ModifyPT(-2, 0),
                        duration: Duration::UntilEndOfTurn
                    }]
                }
            ]
        ),
        chapter!(
            2,
            &[
                Effect::DiscardUpToForPlayers {
                    who: PlayerRel::You,
                    max: u8::MAX
                },
                Effect::CreateTokenN {
                    token: &generated_tokens::CLUE,
                    amount: Amount::Times {
                        base: &Amount::ThisWay(ThisWay::Discarded),
                        factor: 2
                    }
                }
            ]
        ),
        chapter!(
            3,
            &[Effect::ShuffleTargetsIntoYourLibrary],
            targets = Some(TargetReq::up_to(
                TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You),
                3
            ))
        ),
    ],
);

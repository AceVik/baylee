//! Princess Irulan Corrino as rules revision 0 plays it.
//! "You and target opponent each draw" is two instructions, the controller
//! drawing first (fixed in revision 1: one instruction, the active player
//! first, CR 121.2c). A verbatim copy of the definition from before the fix,
//! so a record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PRINCESS_IRULAN_CORRINO,
    oracle_id = "85f20d9d-588a-4b18-8cc3-3796150630ba",
    scryfall_id = "63d31118-94db-43c0-822e-ec7f84de2cea",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Princess Irulan Corrino",
        mana_cost = mana!("{1}{W}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::NOBLE,
            subtypes::creature::ADVISOR
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::NthCardDrawnInTurn {
                who: PlayerRel::You,
                n: 2
            },
            &[Effect::gain_life(2)]
        ),
        triggered!(
            Trigger::NthCardDrawnInTurn {
                who: PlayerRel::EachOpponent,
                n: 2
            },
            &[Effect::LoseLife {
                amount: Amount::Fixed(2),
                target: PlayerRel::EventPlayer
            }]
        ),
        activated!(
            Cost::TAP,
            &[
                Effect::draw(2),
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(2),
                    who: PlayerRel::Chosen
                }
            ],
            target = Some(TargetSpec::AnyOpponent)
        ),
    ],
);

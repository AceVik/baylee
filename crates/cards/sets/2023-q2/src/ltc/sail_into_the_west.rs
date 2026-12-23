//! Sail into the West — {2}{G}{U} — Instant
//! Oracle: Will of the council — Starting with you, each player votes for return or embark. If return gets more votes, each player returns up to two cards from their graveyard to their hand, then you exile Sail into the West. If embark gets more votes or the vote is tied, each player may discard their hand and draw seven cards.
//! Set: LTC #68 — Tales of Middle-earth Commander | Scryfall ID: b293d4cb-0920-46ef-bf4e-fc6a796df290 | Oracle ID: 0a8956d0-bd37-4305-8443-4df043796f6e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SAIL_INTO_THE_WEST,
    oracle_id = "0a8956d0-bd37-4305-8443-4df043796f6e",
    scryfall_id = "b293d4cb-0920-46ef-bf4e-fc6a796df290",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sail into the West",
        mana_cost = mana!("{2}{G}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[Effect::Vote {
        options: &[
            VoteOption {
                name: "Return",
                effects: &[
                    Effect::CaptureAffected {
                        first: &[Effect::ForEachPlayer {
                            players: PlayerRel::EachPlayer,
                            effects: &[Effect::ChooseCard {
                                chooser: PlayerRel::EventPlayer,
                                zone: ChooseZone::Graveyard(PlayerRel::EventPlayer),
                                filter: &Filter::Any,
                                min: 0,
                                max: Amount::Fixed(2),
                                movement: ChooseMove::None,
                                then: &[]
                            }]
                        }],
                        then: &[Effect::ChooseCardEx {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::Graveyard(PlayerRel::EachPlayer),
                            filter: &Filter::IsRemembered,
                            min: 0,
                            max: Amount::Fixed(0),
                            reveal_chosen: false,
                            movement: ChooseMove::None,
                            not_chosen_movement: ChooseMove::Hand,
                            then: &[],
                            for_unchosen: &[]
                        }]
                    },
                    Effect::ExileSource
                ]
            },
            VoteOption {
                name: "Embark",
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::AskPlayers {
                        players: PlayerRel::EachPlayer,
                        needs: AskNeeds::Nothing
                    }],
                    then: &[
                        Effect::DiscardHand {
                            who: PlayerRel::RememberedPlayer
                        },
                        Effect::DrawCardsFor {
                            amount: Amount::Fixed(7),
                            who: PlayerRel::RememberedPlayer
                        }
                    ]
                }]
            }
        ],
        outcome: VoteOutcome::MajorityOrTied { tied_option: 1 },
        secret: false
    }]),],
);

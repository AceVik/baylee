//! Travel Through Caradhras — {5}{G} — Sorcery
//! Oracle: Council's dilemma — Starting with you, each player votes for Redhorn Pass or Mines of Moria. For each Redhorn Pass vote, search your library for a basic land card and put it onto the battlefield tapped. If you search your library this way, shuffle. For each Mines of Moria vote, return a card from your graveyard to your hand.
//! Oracle: Exile Travel Through Caradhras.
//! Set: LTC #44 — Tales of Middle-earth Commander | Scryfall ID: 955058b2-9758-4797-8ffc-c5fbee619309 | Oracle ID: 2d47a98b-5700-4096-b080-32df4d79910c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

const PASS_VOTES: Amount = Amount::ThisWay(ThisWay::VoteCount(0));
const MINES_VOTES: Amount = Amount::ThisWay(ThisWay::VoteCount(1));

card!(
    index = index::TRAVEL_THROUGH_CARADHRAS,
    oracle_id = "2d47a98b-5700-4096-b080-32df4d79910c",
    scryfall_id = "955058b2-9758-4797-8ffc-c5fbee619309",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Travel Through Caradhras",
        mana_cost = mana!("{5}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::Vote {
            options: &[
                VoteOption {
                    name: "Redhorn Pass",
                    // Nobody searches, and nobody shuffles, without a vote for it.
                    effects: &[Effect::IfCondition {
                        condition: Condition::AmountAtLeast(PASS_VOTES, 1),
                        then: &[Effect::SearchLibraryUpTo {
                            filter: &Filter::BASIC_LAND,
                            count: PASS_VOTES,
                            find: &Find::BATTLEFIELD_TAPPED
                        }],
                        otherwise: &[]
                    }]
                },
                VoteOption {
                    name: "Mines of Moria",
                    effects: &[Effect::Repeat {
                        times: MINES_VOTES,
                        effects: &[Effect::ChooseCardEx {
                            chooser: PlayerRel::You,
                            zone: ChooseZone::Graveyard(PlayerRel::You),
                            filter: &Filter::Any,
                            min: 1,
                            max: Amount::Fixed(1),
                            reveal_chosen: false,
                            movement: ChooseMove::Hand,
                            not_chosen_movement: ChooseMove::None,
                            then: &[],
                            for_unchosen: &[]
                        }]
                    }]
                }
            ],
            outcome: VoteOutcome::PerOptionCount,
            secret: false
        },
        Effect::ExileSource
    ]),],
);

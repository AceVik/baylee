//! Truth or Consequences — {2}{U}{R} — Sorcery
//! Oracle: Secret council — Each player secretly votes for truth or consequences, then those votes are revealed. You draw cards equal to the number of truth votes. Then choose an opponent at random. Truth or Consequences deals 3 damage to that player for each consequences vote.
//! Set: WHO #163 — Doctor Who | Scryfall ID: ce8771cc-1042-47b1-b4fa-459c3eeece04 | Oracle ID: 58d944fb-d1ba-4141-baaf-37dd10978656
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TRUTH_OR_CONSEQUENCES,
    oracle_id = "58d944fb-d1ba-4141-baaf-37dd10978656",
    scryfall_id = "ce8771cc-1042-47b1-b4fa-459c3eeece04",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Truth or Consequences",
        mana_cost = mana!("{2}{U}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::Vote {
        options: &[
            VoteOption {
                name: "Truth",
                effects: &[Effect::DrawCards {
                    amount: Amount::ThisWay(ThisWay::VoteCount(0))
                }]
            },
            VoteOption {
                name: "Consequences",
                effects: &[
                    Effect::ChoosePlayerAtRandom {
                        among: PlayerRel::EachOpponent
                    },
                    Effect::DealDamage {
                        amount: Amount::Times {
                            base: &Amount::ThisWay(ThisWay::VoteCount(1)),
                            factor: 3
                        },
                        target: TargetSpec::Player(PlayerRel::Chosen)
                    }
                ]
            }
        ],
        outcome: VoteOutcome::PerOptionCount,
        secret: true
    }]),],
);

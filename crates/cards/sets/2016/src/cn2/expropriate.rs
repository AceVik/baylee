//! Expropriate — {7}{U}{U} — Sorcery
//! Oracle: Council's dilemma — Starting with you, each player votes for time or money. For each time vote, take an extra turn after this one. For each money vote, choose a permanent owned by the voter and gain control of it. Exile Expropriate.
//! Set: CN2 #30 — Conspiracy: Take the Crown | Scryfall ID: 9c8a2a5a-cb9b-4582-a453-085da78584f9 | Oracle ID: a69265b2-0e37-4d86-866e-e4a923233b4d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OF_THE_VOTER: Filter = Filter::OwnedBy(PlayerRel::EventPlayer);

card!(
    index = index::EXPROPRIATE,
    oracle_id = "a69265b2-0e37-4d86-866e-e4a923233b4d",
    scryfall_id = "9c8a2a5a-cb9b-4582-a453-085da78584f9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Expropriate",
        mana_cost = mana!("{7}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::Vote {
            options: &[
                VoteOption {
                    name: "Time",
                    effects: &[Effect::TakeExtraTurn]
                },
                VoteOption {
                    name: "Money",
                    effects: &[Effect::ChooseCard {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Battlefield,
                        filter: &OF_THE_VOTER,
                        min: 1,
                        max: Amount::Fixed(1),
                        movement: ChooseMove::None,
                        then: &[Effect::GainControlEx {
                            target: TargetSpec::EventObject,
                            to: PlayerRel::You,
                            duration: Duration::Indefinitely,
                            untap: false,
                            haste_until_eot: false
                        }]
                    }]
                }
            ],
            outcome: VoteOutcome::RepeatPerVote,
            secret: false
        },
        Effect::ExileSource
    ]),],
);

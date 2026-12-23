//! Teferi's Reproach — {2}{W} — Instant
//! Oracle: Choose target opponent. Until that player's next turn, they gain protection from everything and their life total can't change. All nonland permanents they control phase out. (While they're phased out, they're treated as though they don't exist. They phase in before that player untaps during their next untap step.)
//! Oracle: Exile Teferi's Reproach.
//! Set: FRC #6 — Reality Fracture Commander | Scryfall ID: fb4a1f07-4c1f-4d08-af5d-17f1bb77f9e5 | Oracle ID: 9381b4a5-a8e0-412d-bc7f-ae15afa0f135
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static THEIR_NONLAND: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByYou]);

card!(
    index = index::TEFERI_S_REPROACH,
    oracle_id = "9381b4a5-a8e0-412d-bc7f-ae15afa0f135",
    scryfall_id = "fb4a1f07-4c1f-4d08-af5d-17f1bb77f9e5",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Teferi's Reproach",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            // The effects are that player's: "you" in them is the opponent,
            // and they last until that player's next turn.
            Effect::AsPlayer {
                who: PlayerRel::Chosen,
                effects: &[
                    Effect::continuous(
                        &Filter::Any,
                        Modifier::PlayerProtectionFromEverything {
                            who: PlayerRel::You
                        },
                        Duration::UntilYourNextTurn
                    ),
                    Effect::continuous(
                        &Filter::Any,
                        Modifier::LifeTotalCantChange {
                            who: PlayerRel::You
                        },
                        Duration::UntilYourNextTurn
                    ),
                    Effect::PhaseOutFilter(&THEIR_NONLAND),
                ]
            },
            Effect::ExileSource,
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    )],
);

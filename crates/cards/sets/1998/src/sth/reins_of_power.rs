//! Reins of Power — {2}{U}{U} — Instant
//! Oracle: Untap all creatures you control and all creatures target opponent controls. You and that opponent each gain control of all creatures the other controls until end of turn. Those creatures gain haste until end of turn.
//! Set: CLB #734 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 9b5730aa-c74a-4c74-bb1b-a133a3c353ec | Oracle ID: 96381388-1e82-411c-8290-1f3e909d3b5f
// IMPLEMENTED — written by hand from the Oracle text.

// Held back: Unsafe rule approximation found in Argon PR 394: missing printed cost, restriction, drawback, choice or target/zone semantics; the concrete finding for this card is recorded in docs/history/2026-10-23-argon-review.md.

use baylee_cards_dsl::prelude::*;

static THEIR_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);

static EITHERS_CREATURE: Filter = Filter::Or(&[Filter::YOUR_CREATURE, THEIR_CREATURE]);

card!(
    index = index::REINS_OF_POWER,
    oracle_id = "96381388-1e82-411c-8290-1f3e909d3b5f",
    scryfall_id = "9b5730aa-c74a-4c74-bb1b-a133a3c353ec",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Reins of Power",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::UntapAll {
                filter: &EITHERS_CREATURE
            },
            Effect::CaptureMatching {
                filter: &Filter::YOUR_CREATURE,
                then: &[
                    Effect::GainControlAllEx {
                        filter: &THEIR_CREATURE,
                        to: PlayerRel::You,
                        duration: Duration::UntilEndOfTurn,
                        untap: false,
                        haste_until_eot: true
                    },
                    Effect::GainControlAllEx {
                        filter: &Filter::IsRemembered,
                        to: PlayerRel::Chosen,
                        duration: Duration::UntilEndOfTurn,
                        untap: false,
                        haste_until_eot: true
                    }
                ]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);

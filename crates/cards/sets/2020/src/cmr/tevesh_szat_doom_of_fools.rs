//! Tevesh Szat, Doom of Fools — {4}{B} — Legendary Planeswalker — Szat
//! Oracle: +2: Create two 0/1 black Thrull creature tokens.
//! Oracle: +1: You may sacrifice another creature or planeswalker. If you do, draw two cards, then draw another card if the sacrificed permanent was a commander.
//! Oracle: −10: Gain control of all commanders. Put all commanders from the command zone onto the battlefield under your control.
//! Oracle: Tevesh Szat, Doom of Fools can be your commander.
//! Oracle: Partner
//! Set: CMR #153 — Commander Legends | Scryfall ID: 8f244716-78ab-46f5-b6e9-fc1e6db28052 | Oracle ID: 79a1783f-ea7e-4cdf-95f5-53b383d38c66
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_ONE: Filter = Filter::And(&[
    Filter::Or(&[Filter::CREATURE, Filter::PLANESWALKER]),
    Filter::Another,
]);

card!(
    index = index::TEVESH_SZAT_DOOM_OF_FOOLS,
    oracle_id = "79a1783f-ea7e-4cdf-95f5-53b383d38c66",
    scryfall_id = "8f244716-78ab-46f5-b6e9-fc1e6db28052",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tevesh Szat, Doom of Fools",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::SZAT],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            2,
            &[Effect::CreateTokenN {
                token: &generated_tokens::THRULL_0_1_BLACK,
                amount: Amount::Fixed(2)
            }]
        ),
        loyalty!(
            1,
            &[Effect::CaptureAffected {
                first: &[Effect::MayDo {
                    effects: &[Effect::SacrificeFilter {
                        who: PlayerRel::You,
                        filter: &ANOTHER_ONE
                    }]
                }],
                then: &[
                    Effect::IfCondition {
                        condition: Condition::CapturedCountAtLeast(1),
                        then: &[Effect::draw(2)],
                        otherwise: &[]
                    },
                    // What it was as it left (CR 608.2h): a commander.
                    Effect::IfCondition {
                        condition: Condition::CapturedMatches(&Filter::IsCommander),
                        then: &[Effect::draw(1)],
                        otherwise: &[]
                    }
                ]
            }]
        ),
        loyalty!(
            -10,
            &[
                Effect::GainControlAll {
                    filter: &Filter::IsCommander,
                    to: PlayerRel::You
                },
                Effect::MoveAndModify {
                    subject: MoveSubject::AllInZone {
                        zone: ZoneSel::Command(PlayerRel::EachPlayer),
                        filter: &Filter::IsCommander
                    },
                    expected_origin: Some(ZoneRef::Command),
                    blink: false,
                    owner_control: false,
                    tapped: false,
                    face: None,
                    counters: None,
                    modifiers: &[],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None
                }
            ]
        ),
    ],
);

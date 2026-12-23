//! Twist Allegiance — {6}{R} — Sorcery
//! Oracle: You and target opponent each gain control of all creatures the other controls until end of turn. Untap those creatures. Those creatures gain haste until end of turn.
//! Set: BOK #120 — Betrayers of Kamigawa | Scryfall ID: 24b6607c-0c34-4ffc-b1b7-154417492766 | Oracle ID: 5b33f3f0-80d3-4ea2-b73b-74510c9f6071
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static THEIR_CREATURES: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]);

static THOSE_CREATURES: Filter = Filter::And(&[Filter::CREATURE, Filter::IsRemembered]);

card!(
    index = index::TWIST_ALLEGIANCE,
    oracle_id = "5b33f3f0-80d3-4ea2-b73b-74510c9f6071",
    scryfall_id = "24b6607c-0c34-4ffc-b1b7-154417492766",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Twist Allegiance",
        mana_cost = mana!("{6}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // Their creatures are noted before anything changes hands, so what they gain
        // from you is not taken straight back.
        spell!(
            &[Effect::CaptureMatching {
                filter: &THEIR_CREATURES,
                then: &[
                    Effect::GainControlAllEx {
                        filter: &Filter::YOUR_CREATURE,
                        to: PlayerRel::Chosen,
                        duration: Duration::UntilEndOfTurn,
                        untap: true,
                        haste_until_eot: true
                    },
                    Effect::GainControlAllEx {
                        filter: &THOSE_CREATURES,
                        to: PlayerRel::You,
                        duration: Duration::UntilEndOfTurn,
                        untap: true,
                        haste_until_eot: true
                    }
                ]
            }],
            targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
        ),
    ],
);

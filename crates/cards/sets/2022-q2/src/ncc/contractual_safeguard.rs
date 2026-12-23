//! Contractual Safeguard — {2}{W} — Instant
//! Oracle: Addendum — If you cast this spell during your main phase, put a shield counter on a creature you control. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
//! Oracle: Choose a kind of counter on a creature you control. Put a counter of that kind on each other creature you control.
//! Set: NCC #14 — New Capenna Commander | Scryfall ID: f0428cba-a895-4dbd-b495-8f358bb632cf | Oracle ID: 8ac43884-9f03-4945-98ea-c744d0403f32
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// CR 505.1a: either main phase.
static YOUR_MAIN: Condition = Condition::All(&[
    Condition::SourceWasCastByYou,
    Condition::YourTurn,
    Condition::Not(&Condition::BeforeStep(StepKind::FirstMain)),
    Condition::BeforeStep(StepKind::End),
    Condition::Not(&Condition::DuringCombat),
]);

card!(
    index = index::CONTRACTUAL_SAFEGUARD,
    oracle_id = "8ac43884-9f03-4945-98ea-c744d0403f32",
    scryfall_id = "f0428cba-a895-4dbd-b495-8f358bb632cf",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Contractual Safeguard",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::IfCondition {
            condition: YOUR_MAIN,
            then: &[Effect::PutCountersOnChosenControlled {
                who: PlayerRel::You,
                filter: &Filter::CREATURE,
                kind: CounterKind::Shield,
                count: Amount::Fixed(1)
            }],
            otherwise: &[]
        },
        Effect::SpreadCounterKind {
            from: &Filter::YOUR_CREATURE,
            to: &Filter::YOUR_CREATURE
        }
    ]),],
);

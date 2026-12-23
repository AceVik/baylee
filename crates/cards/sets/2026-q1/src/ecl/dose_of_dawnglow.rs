//! Dose of Dawnglow — {4}{B} — Instant
//! Oracle: Return target creature card from your graveyard to the battlefield. Then if it isn't your main phase, blight 2. (Put two -1/-1 counters on a creature you control.)
//! Set: ECL #100 — Lorwyn Eclipsed | Scryfall ID: 47414323-ca30-45b7-a0b2-6668312bee04 | Oracle ID: f852bc33-e2f8-43be-9e6e-7badd1f894ef
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_MAIN_PHASE: Condition = Condition::All(&[
    Condition::YourTurn,
    Condition::Any(&[
        Condition::DuringStep(StepKind::FirstMain),
        Condition::DuringStep(StepKind::PostcombatMain),
    ]),
]);

card!(
    index = index::DOSE_OF_DAWNGLOW,
    oracle_id = "f852bc33-e2f8-43be-9e6e-7badd1f894ef",
    scryfall_id = "47414323-ca30-45b7-a0b2-6668312bee04",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dose of Dawnglow",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::INSTANT
    )],
    abilities = &[spell!(
        &[
            Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                owner_control: false,
                counters: None
            },
            Effect::IfCondition {
                condition: Condition::Not(&YOUR_MAIN_PHASE),
                then: &[Effect::PutCountersOnChosenControlled {
                    who: PlayerRel::You,
                    filter: &Filter::CREATURE,
                    kind: CounterKind::M1M1,
                    count: Amount::Fixed(2)
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        )))
    )],
);

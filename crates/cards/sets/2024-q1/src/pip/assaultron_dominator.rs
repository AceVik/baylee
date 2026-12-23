//! Assaultron Dominator — {1}{R} — Artifact Creature — Robot
//! Oracle: When this creature enters, you get {E}{E} (two energy counters).
//! Oracle: Whenever an artifact creature you control attacks, you may pay {E}. If you do, put your choice of a +1/+1, first strike, or trample counter on that creature.
//! Set: PIP #54 — Fallout | Scryfall ID: 4112fadb-da03-441a-beeb-1dc90425e3f3 | Oracle ID: 2c7818f4-a818-4603-9af1-05aee2d56ec8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_ROBOT: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::CREATURE, Filter::ControlledByYou]);

card!(
    index = index::ASSAULTRON_DOMINATOR,
    oracle_id = "2c7818f4-a818-4603-9af1-05aee2d56ec8",
    scryfall_id = "4112fadb-da03-441a-beeb-1dc90425e3f3",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Assaultron Dominator",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::ROBOT],
        power = Some(2),
        toughness = Some(2)
    )],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::Energy {
                who: PlayerRel::You,
                amount: Amount::Fixed(2)
            }]
        ),
        triggered!(
            Trigger::Attacks(&YOUR_ROBOT),
            &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::CountersOnYou(CounterKind::Energy), 1),
                then: &[Effect::MayDo {
                    effects: &[Effect::ChooseNumberEx {
                        chooser: PlayerRel::You,
                        min: Amount::Fixed(1),
                        max: Amount::Fixed(1),
                        prompt: NumberChoiceKind::EnergyPayment,
                        pay_cost: Some(VariablePayKind::Energy),
                        then: &[Effect::PutCounterChoice {
                            target: TargetSpec::EventObject,
                            choices: &[
                                CounterKind::P1P1,
                                CounterKind::FirstStrike,
                                CounterKind::Trample
                            ],
                            amount: Amount::Fixed(1)
                        }]
                    }]
                }],
                otherwise: &[]
            }]
        )
    ],
);

//! T-45 Power Armor — {2} — Artifact — Equipment
//! Oracle: When this Equipment enters, you get {E}{E} (two energy counters).
//! Oracle: Equipped creature gets +3/+3 and doesn't untap during its controller's untap step.
//! Oracle: At the beginning of your upkeep, you may pay {E}. If you do, untap equipped creature, then put your choice of a menace, trample, or lifelink counter on it.
//! Oracle: Equip {3}
//! Set: SLD #2452 — Secret Lair Drop | Scryfall ID: 5065ae25-c96e-489b-aea9-d077c2df513d | Oracle ID: 370aced9-d8bc-4abe-b648-4c62b5aee5ba
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::T_45_POWER_ARMOR,
    oracle_id = "370aced9-d8bc-4abe-b648-4c62b5aee5ba",
    scryfall_id = "5065ae25-c96e-489b-aea9-d077c2df513d",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "T-45 Power Armor",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::Energy {
                who: PlayerRel::You,
                amount: Amount::Fixed(2)
            }]
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(3, 3)),
        static_ability!(Filter::AttachedToBySource, Modifier::DoesNotUntap),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::CountersOnYou(CounterKind::Energy), 1),
                then: &[Effect::ChooseNumberEx {
                    chooser: PlayerRel::You,
                    min: Amount::Fixed(0),
                    max: Amount::Fixed(1),
                    prompt: NumberChoiceKind::EnergyPayment,
                    pay_cost: Some(VariablePayKind::Energy),
                    then: &[Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::ResolutionChosenNumber,
                            op: AmountCmp::Equal,
                            right: &Amount::Fixed(1)
                        },
                        then: &[
                            Effect::UntapAll {
                                filter: &Filter::AttachedToBySource
                            },
                            Effect::RepeatEach {
                                domain: RepeatDomain::EachMatchingPermanent(
                                    &Filter::AttachedToBySource
                                ),
                                effects: &[Effect::PutCounterChoice {
                                    target: TargetSpec::EventObject,
                                    choices: &[
                                        CounterKind::Menace,
                                        CounterKind::Trample,
                                        CounterKind::Lifelink
                                    ],
                                    amount: Amount::Fixed(1)
                                }]
                            }
                        ],
                        otherwise: &[]
                    }]
                }],
                otherwise: &[]
            }]
        ),
        equip!(cost!("{3}")),
    ],
);

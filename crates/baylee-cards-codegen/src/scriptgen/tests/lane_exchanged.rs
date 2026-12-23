//! What follows an exchange of control (`scriptgen/lane_exchanged.rs`), and
//! an amount of energy counted as it is paid.

use super::{read, refused};

const DRAKE: &str = "Name:Test Trader\nManaCost:1 U\nTypes:Creature Drake\nPT:3/2\n\
    T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self \
    | Execute$ TrigSwap\n\
    SVar:TrigSwap:DB$ ExchangeControl | Defined$ Self | ValidTgts$ Creature.OppCtrl \
    | RememberExchanged$ True | SubAbility$ DBPower\n\
    SVar:DBPower:DB$ PutCounter | ConditionDefined$ Remembered | ConditionPresent$ Card \
    | Defined$ You | CounterType$ ENERGY | CounterNum$ 4 | SubAbility$ DBLose\n\
    SVar:DBLose:DB$ SacrificeAll | ConditionDefined$ Remembered | ConditionPresent$ Card \
    | Defined$ Targeted | UnlessCost$ PayEnergy<N> | UnlessPayer$ You | SubAbility$ DBCleanup\n\
    SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
    SVar:N:Targeted$CardManaCost\n\
    Oracle:When Test Trader enters, exchange control of Test Trader and target creature an \
    opponent controls. If you do, you get {E}{E}{E}{E}, then sacrifice that creature unless you \
    pay an amount of {E} equal to its mana value.";

const PAIR: &str = "Name:Test Lapse\nManaCost:4 U\nTypes:Sorcery\n\
    A:SP$ ExchangeControl | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2 \
    | TargetsWithDifferentControllers$ True | RememberExchanged$ True | SubAbility$ DBDraw\n\
    SVar:DBDraw:DB$ Draw | NumCards$ 3 | ConditionDefined$ Remembered \
    | ConditionPresent$ Creature.YouDontCtrl | ConditionCompare$ EQ2 | SubAbility$ DBCleanup\n\
    SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
    Oracle:Exchange control of two target creatures controlled by different players. If you \
    control neither creature, draw three cards.";

#[track_caller]
fn holds(script: &str, parts: &[&str]) {
    let card = read(script);
    let text = format!("{:?}", (&card.statics, &card.abilities));
    for part in parts {
        assert!(text.contains(part), "{part} in {text}");
    }
}

#[test]
fn what_an_exchange_does_only_if_it_happens() {
    holds(
        DRAKE,
        &[
            "Effect::ExchangeControlOfSourceAndTarget, Effect::IfCondition { condition: \
             Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ControlChanged), 2)",
            "Effect::Energy { who: PlayerRel::You, amount: Amount::Fixed(4) }, \
             Effect::MayPayEnergyAmountOr { amount: Amount::TargetCmc, effect: \
             &Effect::RememberTargetsThen { then: &[Effect::SacrificeAll { filter: \
             &Filter::IsRemembered }] }",
        ],
    );
    assert!(refused(&DRAKE.replace(". If you do, you", ". You")));
    // Two sentences that ask different things are not one.
    assert!(refused(&DRAKE.replacen(
        "ConditionPresent$ Card",
        "ConditionPresent$ Creature",
        1
    )));
}

#[test]
fn whom_the_exchanged_pair_belongs_to_is_asked_afterwards() {
    holds(
        PAIR,
        &[
            "Effect::RememberTargetsThen { then: &[Effect::ExchangeControl, \
             Effect::IfCondition { condition: Condition::AmountCompare",
            "Filter::And(&[Filter::IsRemembered, Filter::ControlledByYou])",
            "op: AmountCmp::Equal, right: &Amount::Fixed(0)",
            "then: &[Effect::draw(3)]",
            "TargetConstraint::Related(TargetRelation::DifferentControllers)",
        ],
    );
    assert!(refused(&PAIR.replace("EQ2", "GE1")));
    assert!(refused(&PAIR.replace("control neither", "control both")));
}

#[test]
fn an_amount_of_energy_may_buy_the_effect_instead() {
    let coup = "Name:Test Seizure\nManaCost:3 U U\nTypes:Sorcery\n\
        A:SP$ PutCounter | Defined$ You | CounterType$ ENERGY | CounterNum$ 4 \
        | SubAbility$ DBGain\n\
        SVar:DBGain:DB$ GainControl | ValidTgts$ Artifact,Creature | UnlessCost$ PayEnergy<X> \
        | UnlessPayer$ You | UnlessSwitched$ True\n\
        SVar:X:Targeted$CardManaCost";
    holds(
        coup,
        &["Effect::MayPayEnergyEqualToTargetCmcThen { then: &["],
    );
    assert!(refused(
        &coup.replace("Targeted$CardManaCost", "Targeted$CardPower")
    ));
}

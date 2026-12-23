//! The top cards of target players' libraries, exiled, and what is said of
//! each of them (`scriptgen/lane_exiled_tops.rs`).

use super::{read, refused};

fn script(tail: &str) -> String {
    format!(
        "Name:Test Truth\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 1 | ChangeNum$ All | ValidTgts$ Player | TargetMin$ 2 \
         | TargetMax$ 2 | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ DBEach\n\
         SVar:DBEach:DB$ RepeatEach | RepeatCards$ Card.IsRemembered+nonLand | Zone$ Exile \
         | ClearRemembered$ True | RepeatSubAbility$ DBLose\n\
         {tail}\nSVar:X:Remembered$CardManaCost"
    )
}

#[test]
fn each_nonland_card_costs_its_owner_life_and_becomes_plotted() {
    let card = read(&script(
        "SVar:DBLose:DB$ LoseLife | LifeAmount$ X | Defined$ RememberedOwner | SubAbility$ DBPlot\n\
         SVar:DBPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted",
    ));
    let text = format!("{:?}", card.abilities);
    for part in [
        "Effect::CaptureAffected { first: &[Effect::ExileTop { who: PlayerRel::Chosen, \
         count: Amount::Fixed(1) }], then: &[Effect::ForEachRemembered { \
         filter: &Filter::NONLAND, effects: &[Effect::LoseLife { \
         amount: Amount::EventManaValue, target: PlayerRel::EventPlayer }, \
         Effect::Plot { target: TargetSpec::EventObject }] }] }",
        "targets = Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2))",
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
}

#[test]
fn what_is_not_said_of_the_exiled_card_is_refused() {
    for tail in [
        "SVar:DBLose:DB$ LoseLife | LifeAmount$ X | ValidTgts$ Player",
        "SVar:DBLose:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Harnessed",
        "SVar:DBLose:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted \
         | Activate$ False",
    ] {
        assert!(refused(&script(tail)), "{tail}");
    }
}

/// "At the beginning of your end step, you may pay {2}. When you do, …": the
/// two players are the targets of the ability that triggers on the payment,
/// so they are named after it (CR 603.12), and the end step's own trigger has
/// none. `the_tops_of_two_libraries_are_exiled_and_the_nonland_ones_plotted`
/// in the engine plays this ability, word for word.
#[test]
fn the_two_players_are_named_after_the_price_is_paid() {
    let card = read(
        "Name:Test Seer\nManaCost:1 U B\nTypes:Creature Wizard\nPT:1/3\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield \
         | Execute$ TrigPay | TriggerDescription$ At the beginning of your end step, you may pay \
         {2}. When you do, exile the top card of two target players' libraries. For each nonland \
         card exiled this way, its owner loses life equal to its mana value and it becomes \
         plotted.\n\
         SVar:TrigPay:AB$ ImmediateTrigger | Cost$ 2 | Execute$ TrigExile\n\
         SVar:TrigExile:DB$ Dig | DigNum$ 1 | ChangeNum$ All | ValidTgts$ Player | TargetMin$ 2 \
         | TargetMax$ 2 | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ DBEach\n\
         SVar:DBEach:DB$ RepeatEach | RepeatCards$ Card.IsRemembered+nonLand | Zone$ Exile \
         | ClearRemembered$ True | RepeatSubAbility$ DBLose\n\
         SVar:DBLose:DB$ LoseLife | LifeAmount$ X | Defined$ RememberedOwner | SubAbility$ DBPlot\n\
         SVar:DBPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted\n\
         SVar:X:Remembered$CardManaCost",
    );
    assert_eq!(
        card.abilities,
        [
            "triggered!(Trigger::StepBegin { step: StepKind::End, whose: PlayerRel::You }, \
             &[Effect::PlayerMayPayThen { player: PlayerRel::You, mana: Amount::Fixed(2), \
             effects: &[Effect::ReflexiveTrigger { when: ReflexiveWhen::Always, once: true, \
             condition: None, targets: Some(TargetReq::exactly(TargetSpec::AnyPlayer, 2)), \
             remember: TriggerRemember::None, effects: &[Effect::CaptureAffected { \
             first: &[Effect::ExileTop { who: PlayerRel::Chosen, count: Amount::Fixed(1) }], \
             then: &[Effect::ForEachRemembered { filter: &Filter::NONLAND, \
             effects: &[Effect::LoseLife { amount: Amount::EventManaValue, \
             target: PlayerRel::EventPlayer }, Effect::Plot { target: TargetSpec::EventObject }] \
             }] }] }] }])"
        ]
    );
}

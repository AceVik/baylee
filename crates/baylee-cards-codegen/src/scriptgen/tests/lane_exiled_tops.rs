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

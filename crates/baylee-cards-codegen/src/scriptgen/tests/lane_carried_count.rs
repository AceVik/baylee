//! A delayed trigger that brings a number with it
//! (`scriptgen/lane_carried_count.rs`).

use super::{read_with_tokens, refused_with_tokens};

fn script(token: &str) -> String {
    format!(
        "Name:Test Rescue\nManaCost:1 W\nTypes:Instant\nK:Kicker:2 W\n\
         A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Hand \
         | ValidTgts$ Creature.YouOwn | TargetMin$ X | TargetMax$ Y | RememberChanged$ True \
         | SubAbility$ DBLater\n\
         SVar:DBLater:DB$ Effect | Triggers$ Later | RememberObjects$ Remembered \
         | Duration$ Permanent | SubAbility$ DBCleanup\n\
         SVar:Later:Mode$ Phase | Phase$ Upkeep | Execute$ TrigToken | OneOff$ True \
         | TriggerDescription$ At the beginning of the next upkeep, create a token for each.\n\
         {token}\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$Kicked.0.1\nSVar:Y:Count$Kicked.Z.1\n\
         SVar:Z:Count$Valid Creature.YouOwn\nSVar:Returned:Remembered$Amount"
    )
}

/// The number is counted as the trigger is made, and the kicked spell may
/// still name any number of creatures: nothing behind them asks who they were.
#[test]
fn a_token_for_each_returned_creature_at_the_next_upkeep() {
    let card = read_with_tokens(&script(
        "SVar:TrigToken:DB$ Token | TokenScript$ r_1_1_goblin | TokenOwner$ You \
         | TokenAmount$ Returned",
    ));
    let text = format!("{card:?}");
    for part in [
        "targets = Some(TargetReq::one(TargetSpec::Object(",
        "Some(TargetReq::up_to(TargetSpec::Object(",
        "DelayedTriggerWhen::AtStep { step: DelayedStep::Upkeep, whose: None, \
         this_turn_only: false, recurring: false }",
        "remember: TriggerRemember::Counting(&Amount::ThisWay(ThisWay::ReturnedToHand(&Filter::Any)))",
        "Amount::EventAmount",
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
    // The cards themselves, beside their number.
    assert!(refused_with_tokens(&script(
        "SVar:TrigToken:DB$ Token | TokenScript$ r_1_1_goblin | TokenOwner$ RememberedOwner \
         | TokenAmount$ Returned",
    )));
}

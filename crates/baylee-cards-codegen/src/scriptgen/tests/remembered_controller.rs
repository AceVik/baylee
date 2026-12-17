//! "Counter target spell. Its controller … at the beginning of the next
//! turn's upkeep" (Arcane Denial): a `Counter` line that remembers its one
//! spell target, and a next-turn upkeep delayed trigger that remembers that
//! spell's controller, read as `TriggerRemember::TargetController` with the
//! remembered player as the delayed ability's `PlayerRel::EventPlayer`.
//! The scripts are written for these tests, in the reference's syntax.

use super::*;

const DENIAL: &str = "Name:Probe Denial\nManaCost:1 U\nTypes:Instant\n\
     A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | RememberTargets$ True | SubAbility$ DBLater\n\
     SVar:DBLater:DB$ DelayedTrigger | NextTurn$ True | Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | RememberObjects$ RememberedController | Execute$ DBDraw | SubAbility$ DBClear\n\
     SVar:DBDraw:DB$ Draw | NumCards$ 3 | Defined$ DelayTriggerRemembered | Upto$ True\n\
     SVar:DBClear:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn a_countered_spells_controller_is_remembered_for_the_next_turns_upkeep() {
    let body = read(DENIAL);
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    let spell = &body.abilities[0];
    assert!(spell.contains("Effect::CounterTargetSpell"), "{spell}");
    assert!(
        spell.contains(
            "Effect::RegisterDelayedTrigger { when: DelayedTriggerWhen::AtStep { step: DelayedStep::Upkeep, \
             whose: None, this_turn_only: false, recurring: false }, condition: None, targets: None, \
             remember: TriggerRemember::TargetController"
        ),
        "{spell}"
    );
    assert!(
        spell.contains(
            "Effect::ChooseNumberEx { chooser: PlayerRel::EventPlayer, min: Amount::Fixed(0), \
             max: Amount::Fixed(3), prompt: NumberChoiceKind::Choice, pay_cost: None, \
             then: &[Effect::DrawCardsFor { amount: Amount::ResolutionChosenNumber, who: PlayerRel::EventPlayer }] }"
        ),
        "{spell}"
    );
    assert!(
        spell.contains("targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))"),
        "{spell}"
    );
}

/// Remembering a target nothing reads back as a controller says nothing the
/// reader can check, and an upkeep trigger that is not the next turn's and
/// names nobody's turn stays refused.
#[test]
fn the_controller_needs_a_remembered_counter_target() {
    assert!(refused(&DENIAL.replace(" | RememberTargets$ True", "")));
    assert!(refused(&DENIAL.replace("NextTurn$ True | ", "")));
    assert!(refused(&DENIAL.replace(
        "RememberObjects$ RememberedController",
        "RememberObjects$ RememberedCard"
    )));
    // `RememberTargets$` with no spell target of its own line.
    assert!(refused(
        "Name:Probe Echo\nManaCost:U\nTypes:Instant\n\
         A:SP$ Counter | Defined$ TriggeredSpellAbility | RememberTargets$ True | SubAbility$ DBLater\n\
         SVar:DBLater:DB$ DelayedTrigger | NextTurn$ True | Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | RememberObjects$ RememberedController | Execute$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | Defined$ DelayTriggerRemembered"
    ));
}

/// "The next turn's upkeep" is the one `NextTurn$` names; with another step,
/// or with one player's turn, it is no sentence this reader knows.
#[test]
fn next_turn_is_read_only_for_any_players_upkeep() {
    assert!(refused(
        &DENIAL.replace("Phase$ Upkeep", "Phase$ End of Turn")
    ));
    assert!(refused(
        &DENIAL.replace("ValidPlayer$ Player", "ValidPlayer$ You")
    ));
    assert!(
        read(&DENIAL.replace("ValidPlayer$ Player | ", "")).abilities[0]
            .contains("remember: TriggerRemember::TargetController")
    );
}

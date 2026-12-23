//! One of two targets is named as the spell resolves, and each half of the
//! rest speaks of one of them.

use super::{read, refused};

fn spell(rules: &str) -> String {
    format!("Name:Test Trial\nManaCost:1 R\nTypes:Sorcery\n{rules}")
}

fn two_of_one_player(chooser: &str, one: &str, other: &str) -> String {
    spell(&format!(
        "A:SP$ TargetOnly | ValidTgts$ Creature.OppCtrl | TargetMin$ 2 | TargetMax$ 2 \
         | TargetsWithSameController$ True | SubAbility$ Pick\n\
         SVar:Pick:DB$ ChooseCard | Defined$ {chooser} | Mandatory$ True \
         | Choices$ Creature.targetedBy | ChoiceTitle$ Choose one | SubAbility$ One\n\
         SVar:One:DB$ {one} | SubAbility$ Other\nSVar:Other:DB$ {other}"
    ))
}

/// The controller of both names one; each half gets its own creature.
#[test]
fn their_controller_names_one_of_two_targets() {
    let text = read(&two_of_one_player(
        "TargetedController",
        "DealDamage | NumDmg$ 5 | Defined$ ChosenCard",
        "Pump | Defined$ Targeted.!ChosenCard | KW$ HIDDEN CARDNAME can't block.",
    ))
    .abilities
    .join("\n");
    let (one, other) = text
        .split_once("for_unchosen: ")
        .expect("both halves are read");
    assert!(
        one.contains("chooser: PlayerRel::ControllerOfTarget, zone: ChooseZone::Remembered")
            && one.contains("Effect::DealDamage")
            && one.contains("TargetSpec::EventObject"),
        "{text}"
    );
    assert!(!other.contains("DealDamage"), "{text}");
    assert!(
        text.contains(
            "TargetReq::exactly(TargetSpec::Object(&Filter::OPPONENT_CREATURE), 2)\
             .with_constraint(TargetConstraint::SameController)"
        ),
        "{text}"
    );
}

/// An instruction that speaks of both, of neither, or of the one after the
/// other was dealt with is refused.
#[test]
fn a_half_that_speaks_of_something_else_is_refused() {
    let damage = "DealDamage | NumDmg$ 5 | Defined$ ChosenCard";
    for other in [
        "DealDamage | NumDmg$ 1 | Defined$ Targeted",
        "Draw | NumCards$ 1",
        "DealDamage | NumDmg$ 1 | Defined$ Remembered",
    ] {
        assert!(
            refused(&two_of_one_player("TargetedController", damage, other)),
            "{other}"
        );
    }
    // Who names it must be somebody the targets or the choice in front name.
    assert!(refused(&two_of_one_player(
        "TriggeredPlayer",
        damage,
        "DealDamage | NumDmg$ 1 | Defined$ Targeted.!ChosenCard"
    )));
}

/// An opponent of the caster's choice names one of two cards in the caster's
/// graveyard.
#[test]
fn an_opponent_names_one_of_two_cards() {
    let text = read(&spell(
        "A:SP$ TargetOnly | TargetMin$ 0 | TargetMax$ 2 | ValidTgts$ Creature.YouOwn \
         | TgtZone$ Graveyard | RememberObjects$ Targeted | SubAbility$ Opp\n\
         SVar:Opp:DB$ ChoosePlayer | Defined$ You | Choices$ Player.Opponent \
         | SubAbility$ Pick\n\
         SVar:Pick:DB$ ChooseCard | Choices$ Card.IsRemembered | ChoiceZone$ Graveyard \
         | Defined$ ChosenPlayer | Mandatory$ True | ForgetChosen$ True | SubAbility$ One\n\
         SVar:One:DB$ ChangeZone | Defined$ ChosenCard | Origin$ Graveyard | Destination$ Hand \
         | SubAbility$ Other\n\
         SVar:Other:DB$ ChangeZone | Defined$ Remembered | Origin$ Graveyard \
         | Destination$ Battlefield | GainControl$ True | SubAbility$ End\n\
         SVar:End:DB$ Cleanup | ClearRemembered$ True | ClearChosenCard$ True",
    ))
    .abilities
    .join("\n");
    assert!(
        text.contains(
            "Effect::ChoosePlayerFrom { among: PlayerRel::Opponent }, \
             Effect::RememberTargetsThen { then: &[Effect::ChooseCardEx { \
             chooser: PlayerRel::Chosen, zone: ChooseZone::Remembered"
        ),
        "{text}"
    );
    assert!(text.contains("TargetReq::up_to("), "{text}");
}

/// Some of the targets are picked at random, and what is left behind them is
/// what was not picked.
#[test]
fn some_of_the_targets_return_at_random() {
    let waltz = spell(
        "A:SP$ TargetOnly | TargetMin$ 3 | TargetMax$ 3 | ValidTgts$ Creature.YouOwn \
         | TgtZone$ Graveyard | RememberObjects$ Targeted | SubAbility$ Two\n\
         SVar:Two:DB$ ChangeZone | ChangeType$ Card.IsRemembered | ChangeNum$ 2 \
         | Origin$ Graveyard | Destination$ Battlefield | AtRandom$ True | Hidden$ True \
         | ForgetChanged$ True | SubAbility$ Rest\n\
         SVar:Rest:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Graveyard \
         | Destination$ Library | LibraryPosition$ -1 | ForgetChanged$ True",
    );
    let text = read(&waltz).abilities.join("\n");
    let (back, rest) = text
        .split_once("ChooseMove::Battlefield { tapped: false }")
        .expect("two return");
    assert!(
        back.contains("max: Amount::Fixed(2), at_random: true")
            && rest.contains("max: Amount::Fixed(3), at_random: true")
            && rest.contains("ChooseMove::BottomOfLibrary"),
        "{text}"
    );
    for (from, to) in [
        ("ChangeNum$ 2", "ChangeNum$ 3"),
        ("LibraryPosition$ -1", "LibraryPosition$ 0"),
        ("RememberObjects$ Targeted | ", ""),
    ] {
        assert!(refused(&waltz.replace(from, to)), "{to}");
    }
}

/// "Tap up to two target creatures. Put a stun counter on either of them.
/// Then put a stun counter on either of them": you name one, each time anew.
#[test]
fn a_counter_goes_on_one_of_the_targets() {
    const TWICE: &str = "A:SP$ Tap | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 2 | SubAbility$ One\n\
         SVar:One:DB$ PutCounter | Choices$ Card.targetedBy | ChoiceTitle$ Choose one \
         | CounterType$ STUN | CounterNum$ 1 | SubAbility$ Two\n\
         SVar:Two:DB$ PutCounter | Choices$ Creature.targetedBy | CounterType$ STUN | CounterNum$ 1";
    let text = read(&spell(TWICE)).abilities.join("\n");
    let named = "Effect::RememberTargetsThen { then: &[Effect::ChooseCardEx { chooser: PlayerRel::You, \
                 zone: ChooseZone::Remembered";
    assert_eq!(text.matches(named).count(), 2, "{text}");
    assert_eq!(text.matches("CounterKind::Stun").count(), 2, "{text}");
    assert_eq!(text.matches("for_unchosen: &[] }").count(), 2, "{text}");
    assert!(refused(&spell(&TWICE.replace(
        "Card.targetedBy",
        "Card.targetedBy | Chooser$ Opponent"
    ))));
}

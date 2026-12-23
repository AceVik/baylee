//! Words a script leaves out and its sentence has ([`super::super::as_printed`]).

use super::{parse, read, refused};

fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}")
}

/// Everything the reader writes for a script, as one text.
fn said(lines: &str) -> String {
    let body = read(&creature(lines));
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

/// Whether what was read leaves out the permanent the ability is of.
fn another(read: &str) -> bool {
    read.contains("Filter::Another") || read.contains("Filter::ANOTHER_CREATURE")
}

#[test]
fn another_target_of_an_activated_ability_is_not_its_own_permanent() {
    let line = |target: &str, sentence: &str| {
        format!(
            "A:AB$ Pump | Cost$ T | ValidTgts$ {target} | NumAtt$ +2 | SpellDescription$ {sentence}"
        )
    };
    let other = said(&line(
        "Creature",
        "Another target creature gets +2/+0 until end of turn.",
    ));
    assert!(another(&other), "{other}");
    let yours = said(&line(
        "Creature.YouCtrl",
        "Another target creature you control gets +2/+0 until end of turn.",
    ));
    assert!(another(&yours), "{yours}");
    // The card does not print the word.
    let any = said(&line(
        "Creature",
        "Target creature gets +2/+0 until end of turn.",
    ));
    assert!(!another(&any), "{any}");
}

/// The ban on attacking is no ability of the creature, and it is given after
/// the creature has lost its own.
#[test]
fn what_loses_all_abilities_keeps_the_ban_of_the_same_sentence() {
    let read = said(
        "A:AB$ Effect | Cost$ T | ValidTgts$ Creature | StaticAbilities$ Held | RememberObjects$ Targeted | SpellDescription$ Target creature loses all abilities and can't attack or block this turn.\n\
         SVar:Held:Mode$ Continuous | Affected$ Card.IsRemembered | AddHiddenKeyword$ CARDNAME can't attack or block. | RemoveAllAbilities$ True",
    );
    let at = |word: &str| read.find(word).unwrap_or_else(|| panic!("{word}: {read}"));
    assert!(at("LoseAllAbilities") < at("CANT_ATTACK"), "{read}");
}

#[test]
fn one_other_target_of_a_trigger_is_other_than_the_creature_it_names() {
    let lines = |sentence: &str| {
        format!(
            "T:Mode$ Attacks | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Grow | TriggerDescription$ {sentence}\n\
             SVar:Grow:DB$ PutCounter | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 1 | CounterType$ P1P1 | CounterNum$ 1"
        )
    };
    let named = said(&lines(
        "Whenever a creature you control attacks, if CARDNAME is untapped, put a +1/+1 counter on up to one other target creature.",
    ));
    assert!(another(&named), "{named}");
    // Other than the attacker, which this selector cannot say: left alone.
    let attacker = said(&lines(
        "Whenever a creature you control attacks, put a +1/+1 counter on up to one other target creature.",
    ));
    assert!(!another(&attacker), "{attacker}");
}

/// Two targets are other than one another, whatever the source is.
#[test]
fn another_target_after_a_first_one_stays_as_the_script_has_it() {
    let script = parse(&creature(
        "A:AB$ Pump | Cost$ T | ValidTgts$ Creature | NumAtt$ +2 | SubAbility$ Shrink | SpellDescription$ Target creature gets +2/+0 until end of turn. Another target creature gets -2/-0 until end of turn.\n\
         SVar:Shrink:DB$ Pump | ValidTgts$ Creature | NumAtt$ -2",
    ));
    assert!(script.rules[0].1.contains("ValidTgts$ Creature |"));
    assert!(script.svars["Shrink"].contains("ValidTgts$ Creature |"));
}

#[test]
fn a_human_soldier_token_is_made_from_the_script_that_is_one() {
    let lines = |sentence: &str| {
        format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Muster | TriggerDescription$ When CARDNAME enters, create {sentence}.\n\
             SVar:Muster:DB$ Token | TokenScript$ w_1_1_human"
        )
    };
    let soldier = parse(&creature(&lines(
        "a 1/1 white Human Soldier creature token",
    )));
    assert!(soldier.svars["Muster"].ends_with("TokenScript$ w_1_1_human_soldier"));
    let human = parse(&creature(&lines("a 1/1 white Human creature token")));
    assert!(human.svars["Muster"].ends_with("TokenScript$ w_1_1_human"));
}

/// Every grown creature is one of those counted, so "the others" are their
/// number less one; a bonus whose grown creatures are not counted is refused.
#[test]
fn a_bonus_for_each_other_one_counts_less_one() {
    let bonus = |affected: &str, counted: &str, stats: &str| {
        creature(&format!(
            "S:Mode$ Continuous | Affected$ {affected} | {stats} | Description$ They grow.\n\
             SVar:AffectedX:Count$Valid {counted}"
        ))
    };
    let power = read(&bonus(
        "Goblin.YouCtrl",
        "Goblin.YouCtrl+Other",
        "AddPower$ AffectedX",
    ));
    let text = format!("{}{}", power.statics, power.abilities.join("\n"));
    assert!(text.contains("right: &Amount::Fixed(1)"), "{text}");
    assert!(text.contains("toughness: Amount::Fixed(0)"), "{text}");
    assert!(!text.contains("Filter::Another"), "{text}");
    assert!(refused(&bonus(
        "Goblin.YouCtrl",
        "Elf.YouCtrl+Other",
        "AddPower$ AffectedX"
    )));
}

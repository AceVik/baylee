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

/// Whether what was read takes only the player's own, or only an opponent's.
fn somebodys(read: &str) -> bool {
    [
        "YOUR_CREATURE",
        "ControlledByYou",
        "OPPONENT_CREATURE",
        "ControlledByOpponent",
    ]
    .iter()
    .any(|filter| read.contains(filter))
}

/// The selector says whose the target is and the card does not: the card is
/// right (CR 115.1). The other line's "you control" is about other creatures.
#[test]
fn a_target_is_somebodys_only_where_the_card_says_so() {
    let line = |target: &str, printed: &str| {
        said(&format!(
            "A:AB$ Pump | Cost$ T | ValidTgts$ {target} | NumAtt$ +2 | SpellDescription$ {printed}\n\
             A:AB$ Draw | Cost$ 9 | NumCards$ 1 | SpellDescription$ Draw a card.\n\
             Oracle:{{T}}: {printed}\\n{{9}}: Draw a card. (Creatures you control watch.)"
        ))
    };
    for target in [
        "Creature.YouCtrl",
        "Creature.OppCtrl",
        "Creature.YouDontCtrl",
    ] {
        let anybodys = line(target, "Target creature gets +2/+0 until end of turn.");
        assert!(!somebodys(&anybodys), "{target}: {anybodys}");
        assert!(
            anybodys.contains("Filter::CREATURE"),
            "{target}: {anybodys}"
        );
    }
    // What else the selector asks for stays.
    let flying = line(
        "Creature.YouCtrl+withFlying",
        "Target creature with flying gets +2/+0 until end of turn.",
    );
    assert!(!somebodys(&flying) && flying.contains("FLYING"), "{flying}");
    // The card says it.
    for (target, printed) in [
        (
            "Creature.YouCtrl",
            "Target creature you control gets +2/+0 until end of turn.",
        ),
        (
            "Creature.OppCtrl",
            "Target creature an opponent controls gets +2/+0 until end of turn.",
        ),
        (
            "Creature.YouDontCtrl",
            "Target creature you don't control gets +2/+0 until end of turn.",
        ),
        (
            "Creature.OppCtrl",
            "Target creature another player controls gets +2/+0 until end of turn.",
        ),
        (
            "Creature.OppCtrl",
            "Target creature of another player's gets +2/+0 until end of turn.",
        ),
    ] {
        let theirs = line(target, printed);
        assert!(
            somebodys(&theirs) || theirs.contains("Filter::Not"),
            "{target}: {theirs}"
        );
    }
}

#[test]
fn a_forest_count_does_not_restrict_the_target() {
    for (whose, selector) in [("", "Creature"), (" you control", "Creature.YouCtrl")] {
        let printed = format!(
            "Target creature{whose} gets +1/+1 until end of turn for each Forest you control."
        );
        let script = parse(&creature(&format!(
            "A:AB$ Pump | Cost$ T | ValidTgts$ Creature.YouCtrl | NumAtt$ +X | NumDef$ +X | SpellDescription$ {printed}\n\
             SVar:X:Count$Valid Forest.YouCtrl\nOracle:{{T}}: {printed}"
        )));
        let text = &script.rules[0].1;
        assert!(text.contains(&format!("ValidTgts$ {selector} |")), "{text}");
    }
}

/// Nobody controls a spell by a word of the card's: the player who cast it does.
#[test]
fn a_spell_is_whose_it_was_cast_by() {
    let target = |printed: &str| {
        let script = parse(&format!(
            "Name:Ledger Echo\nManaCost:R\nTypes:Instant\n\
             A:SP$ CopySpellAbility | ValidTgts$ Instant.YouCtrl,Sorcery.YouCtrl | TargetType$ Spell | SpellDescription$ {printed}\n\
             Oracle:{printed}"
        ));
        script.rules[0]
            .1
            .contains("ValidTgts$ Instant.YouCtrl,Sorcery.YouCtrl")
    };
    assert!(target(
        "Copy target instant or sorcery spell you cast. You may choose new targets for the copy."
    ));
    assert!(!target(
        "Copy target instant or sorcery spell. You may choose new targets for the copy."
    ));
}

/// One printed line that the script describes in two halves, the target in the first.
#[test]
fn half_a_line_is_held_against_the_whole_of_it() {
    let line = |rest: &str| {
        said(&format!(
            "A:AB$ Pump | Cost$ T | ValidTgts$ Creature.YouCtrl | NumAtt$ +2 | SubAbility$ Read | SpellDescription$ Target creature gets +2/+0 until end of turn.\n\
             SVar:Read:DB$ Draw | NumCards$ 1 | SpellDescription$ {rest}\n\
             Oracle:{{T}}: Target creature gets +2/+0 until end of turn. {rest}"
        ))
    };
    let anybodys = line("Then you draw a card, and each other player may draw one as well.");
    assert!(!somebodys(&anybodys), "{anybodys}");
}

/// "Your graveyard" says where a target is only in the target's own sentence.
#[test]
fn a_graveyard_in_another_sentence_says_nothing_about_the_target() {
    let line = |printed: &str| {
        said(&format!(
            "A:AB$ Pump | Cost$ T | ValidTgts$ Creature.YouCtrl | NumAtt$ +2 | SpellDescription$ {printed}\n\
             Oracle:{{T}}: {printed}"
        ))
    };
    let anybodys = line(
        "Target creature gets +2/+0 until end of turn. Activate only if there is a card in your graveyard.",
    );
    assert!(!somebodys(&anybodys), "{anybodys}");
}

/// A script whose card text has no such line gives nothing to hold it against.
#[test]
fn a_selector_no_printed_line_describes_stays() {
    let read = said(
        "A:AB$ Pump | Cost$ T | ValidTgts$ Creature.YouCtrl | NumAtt$ +2 | SpellDescription$ Target creature gets +2/+0 until end of turn.\n\
         Oracle:Flying",
    );
    assert!(somebodys(&read), "{read}");
}

/// A mode has its sentence in an `SVar` of its own, which no rules line plays.
#[test]
fn the_target_of_a_mode_is_held_against_the_modes_own_sentence() {
    let charm = |printed: &str| {
        let body = read(&format!(
            "Name:Ledger Charm\nManaCost:R\nTypes:Instant\n\
             A:SP$ Charm | Choices$ Grow,Look\n\
             SVar:Grow:DB$ PutCounter | ValidTgts$ Creature.YouCtrl | ValidTgtsDesc$ creature you control | CounterType$ P1P1 | CounterNum$ 1 | SpellDescription$ {printed}\n\
             SVar:Look:DB$ Draw | NumCards$ 1 | SpellDescription$ Draw a card.\n\
             Oracle:Choose one \u{2014}\\n\u{2022} {printed}\\n\u{2022} Draw a card."
        ));
        format!("{}{}", body.statics, body.abilities.join("\n"))
    };
    let anybodys = charm("Put a +1/+1 counter on target creature.");
    assert!(!somebodys(&anybodys), "{anybodys}");
    let yours = charm("Put a +1/+1 counter on target creature you control.");
    assert!(somebodys(&yours), "{yours}");
}

/// What the target's own sentence says counts, and of it what stands behind the
/// "target": "you control" before it is about another creature.
#[test]
fn what_stands_before_the_target_says_nothing_about_it() {
    let trigger = |printed: &str| {
        said(&format!(
            "T:Mode$ Attacks | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Free | TriggerDescription$ {printed}\n\
             SVar:Free:DB$ Untap | ValidTgts$ Creature.YouCtrl\n\
             Oracle:{printed}"
        ))
    };
    let targets = |read: &str| {
        let at = read.find("targets = ").expect("the trigger has a target");
        somebodys(&read[at..])
    };
    assert!(!targets(&trigger(
        "Whenever a creature you control attacks, untap target creature."
    )));
    assert!(targets(&trigger(
        "Whenever a creature you control attacks, untap target creature you control."
    )));
}

/// A spell of two printed lines: the second target is held against the second.
#[test]
fn each_target_of_a_spell_is_held_against_its_own_line() {
    let spell = "Name:Ledger Lesson\nManaCost:R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 4 | SubAbility$ Grow | SpellDescription$ CARDNAME deals 4 damage to target creature.\n\
         SVar:Grow:DB$ PutCounter | ValidTgts$ Creature.YouCtrl | CounterType$ P1P1 | CounterNum$ 1 | SpellDescription$ Put a +1/+1 counter on target creature you control.\n\
         Oracle:Ledger Lesson deals 4 damage to target creature.\\nPut a +1/+1 counter on target creature you control.";
    let script = parse(spell);
    assert!(script.svars["Grow"].contains("ValidTgts$ Creature.YouCtrl"));
}

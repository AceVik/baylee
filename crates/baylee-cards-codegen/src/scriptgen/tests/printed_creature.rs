//! The noun a selector leaves out ([`super::super::printed_creature`]).

use super::super::as_printed::param;
use super::parse;

fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}")
}

#[test]
fn a_type_printed_as_a_creature_is_selected_as_one() {
    let script = parse(&creature(
        "S:Mode$ Continuous | Affected$ Card.Self,Goblin.YouCtrl | AddKeyword$ Reach | Description$ CARDNAME and other Goblin creatures you control have reach.\n\
         S:Mode$ Continuous | Affected$ Goblin | AddPower$ 1 | Description$ Goblins get +1/+0.\n\
         A:AB$ Pump | Cost$ T | ValidTgts$ Goblin.YouCtrl | NumAtt$ +1 | SpellDescription$ Target Goblin creature you control gets +1/+0 until end of turn.",
    ));
    assert!(
        script.rules[0]
            .1
            .contains("Affected$ Card.Self,Creature.Goblin+YouCtrl |"),
        "{:?}",
        script.rules[0]
    );
    assert!(
        script.rules[1].1.contains("Affected$ Goblin |"),
        "{:?}",
        script.rules[1]
    );
    assert!(
        script.rules[2]
            .1
            .contains("ValidTgts$ Creature.Goblin+YouCtrl |"),
        "{:?}",
        script.rules[2]
    );
}

/// What a line selects where its sentence has the noun for something else.
#[test]
fn a_noun_that_is_not_about_the_selector_is_left_alone() {
    let selected = |key: &str, selector: &str, rest: &str| {
        let script = parse(&creature(&format!("{key}$ {selector} | {rest}")));
        let body = &script.rules[0].1;
        assert!(body.contains(&format!("$ {selector} |")), "{body}");
    };
    let affects = "S:Mode$ Continuous | Affected";
    // The ones that are no Goblins.
    selected(
        "A:AB$ ChangeZone | Cost$ T | Origin$ Graveyard | Destination$ Hand | ValidTgts",
        "Goblin.YouOwn",
        "SpellDescription$ Return target Goblin card from your graveyard to your hand. Then each non-Goblin creature gets -1/-1 until end of turn.",
    );
    // A player is no creature type, wherever the list stands.
    selected(
        "A:AB$ PreventDamage | Cost$ T | Amount$ 1 | ValidTgts",
        "Creature.Goblin,Player,Planeswalker",
        "SpellDescription$ Prevent the next 1 damage that would be dealt to target player, planeswalker, or Goblin creature this turn.",
    );
    // The noun of the word before it.
    selected(
        "A:AB$ ChangeZone | Cost$ T | Origin$ Battlefield | Destination$ Hand | ValidTgts",
        "Goblin.YouCtrl,Creature.Artifact+YouCtrl",
        "SpellDescription$ Return target Goblin or artifact creature you control to its owner's hand.",
    );
    // What they become.
    selected(
        affects,
        "Goblin",
        "AddType$ Creature | Description$ All Goblins are 1/1 red Goblin creatures in addition to their other types.",
    );
    // What an ability they are given is about.
    selected(
        affects,
        "Goblin",
        "AddKeyword$ Reach | Description$ All Goblins have \"{T}: Target Goblin creature gets +1/+0 until end of turn.\"",
    );
    // The card has another wording than the script's description.
    selected(
        affects,
        "Goblin.YouCtrl",
        "AddKeyword$ Reach | Description$ Goblin creatures you control have reach.\nOracle:Goblins you control have reach.",
    );
}

/// "Each Goblin, Orc, and Wolf creature": the noun is that of all three.
#[test]
fn a_noun_behind_a_list_belongs_to_every_type_in_it() {
    let script = parse(&creature(
        "S:Mode$ Continuous | Affected$ Goblin.YouCtrl,Orc.YouCtrl,Wolf.YouCtrl | AddKeyword$ Reach | Description$ Each Goblin, Orc, and Wolf creature you control has reach.",
    ));
    assert!(
        script.rules[0].1.contains(
            "Affected$ Creature.Goblin+YouCtrl,Creature.Orc+YouCtrl,Creature.Wolf+YouCtrl |"
        ),
        "{:?}",
        script.rules[0]
    );
}

/// The trigger is about any Goblin, what it does about the Goblin creatures.
#[test]
fn the_event_and_what_it_does_are_two_selectors() {
    let script = parse(&creature(
        "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Goblin.Other+YouCtrl | Execute$ Grow | TriggerDescription$ Whenever another Goblin you control enters, put a +1/+1 counter on each Goblin creature you control.\n\
         SVar:Grow:DB$ PutCounterAll | ValidCards$ Goblin.YouCtrl | CounterType$ P1P1 | CounterNum$ 1",
    ));
    assert!(
        script.rules[0]
            .1
            .contains("ValidCard$ Goblin.Other+YouCtrl |"),
        "{:?}",
        script.rules[0]
    );
    assert!(script.svars["Grow"].contains("ValidCards$ Creature.Goblin+YouCtrl |"));
}

/// "Create a Goblin creature token" says nothing about what is selected.
#[test]
fn a_created_token_is_not_the_printed_noun() {
    let script = parse(&creature(
        "A:AB$ PutCounterAll | Cost$ T | ValidCards$ Goblin.YouCtrl | CounterType$ P1P1 | CounterNum$ 1 | SubAbility$ Make | SpellDescription$ Put a +1/+1 counter on each Goblin you control, then create a 1/1 red Goblin creature token.\n\
         SVar:Make:DB$ Token | TokenScript$ r_1_1_goblin",
    ));
    assert!(
        script.rules[0].1.contains("ValidCards$ Goblin.YouCtrl |"),
        "{:?}",
        script.rules[0]
    );
}

#[test]
fn a_count_of_creatures_you_control_counts_yours() {
    let script = |sentence: &str| {
        parse(&creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Study | TriggerDescription$ Whenever CARDNAME attacks, {sentence}.\n\
             SVar:Study:DB$ Draw | NumCards$ X\nSVar:X:Count$Valid Creature.attacking"
        )))
    };
    let yours = script("draw a card for each attacking creature you control");
    assert_eq!(yours.svars["X"], "Count$Valid Creature.attacking+YouCtrl");
    let all = script("draw a card for each attacking creature");
    assert_eq!(all.svars["X"], "Count$Valid Creature.attacking");
}

/// "Another Goblin creature": the type stands behind "other".
#[test]
fn the_type_may_stand_anywhere_in_the_selector() {
    let script = parse(&creature(
        "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Other+Goblin | Execute$ Grow | TriggerDescription$ Whenever another Goblin creature dies, put a +1/+1 counter on CARDNAME.\n\
         SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    ));
    assert!(
        script.rules[0]
            .1
            .contains("ValidCard$ Creature.Goblin+Other |"),
        "{:?}",
        script.rules[0]
    );
}

/// "As long as you control a Goblin creature": what has to be there.
#[test]
fn a_condition_names_a_creature_too() {
    let script = parse(&creature(
        "S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ 1 | IsPresent$ Goblin.YouCtrl | Description$ As long as you control a Goblin creature, CARDNAME gets +1/+0.\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ Goblin.Other+YouCtrl | Execute$ Slay | TriggerDescription$ Whenever CARDNAME attacks, if you control another Goblin creature, destroy target Goblin.\n\
         SVar:Slay:DB$ Destroy | ValidTgts$ Goblin",
    ));
    for (at, condition) in [
        (0, "IsPresent$ Creature.Goblin+YouCtrl |"),
        (1, "IsPresent$ Creature.Goblin+Other+YouCtrl |"),
    ] {
        let body = &script.rules[at].1;
        assert!(body.contains(condition), "{body}");
    }
    assert!(script.svars["Slay"].ends_with("ValidTgts$ Goblin"));
}

/// The noun of what is put down is not that of what is counted after it, nor
/// the other way round.
#[test]
fn a_condition_and_a_selector_have_their_own_words() {
    let read = |sentence: &str| {
        let script = parse(&creature(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Put | TriggerDescription$ At the beginning of your upkeep, {sentence}.\n\
             SVar:Put:DB$ ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ Card.Goblin | SubAbility$ Win\n\
             SVar:Win:DB$ WinsGame | Defined$ You | ConditionPresent$ Goblin.YouCtrl | ConditionCompare$ GE10"
        )));
        let of = |name: &str, key: &str| param(&script.svars[name], key).unwrap().to_string();
        (of("Put", "ChangeType"), of("Win", "ConditionPresent"))
    };
    let (put, counted) = read(
        "you may put a Goblin creature card from your hand onto the battlefield. Then if you control ten or more Goblins, you win the game",
    );
    assert_eq!(put, "Creature.Goblin");
    assert_eq!(counted, "Goblin.YouCtrl");
    let (put, counted) = read(
        "you may put a Goblin card from your hand onto the battlefield. Then if you control ten or more Goblin creatures, you win the game",
    );
    assert_eq!(put, "Card.Goblin");
    assert_eq!(counted, "Creature.Goblin+YouCtrl");
}

/// The script says "all Goblins", the card "Goblin creatures": the card is
/// right.
#[test]
fn the_words_of_the_card_win_over_those_of_the_script() {
    let affected = |oracle: &str| {
        let script = parse(&creature(&format!(
            "S:Mode$ Continuous | Affected$ Goblin | AddKeyword$ Reach | Description$ All Goblins have reach during your turn.\n\
             Oracle:Trample\\n{oracle}"
        )));
        param(&script.rules[0].1, "Affected").unwrap().to_string()
    };
    assert_eq!(
        affected("Goblin creatures have reach during your turn."),
        "Creature.Goblin"
    );
    assert_eq!(affected("Goblins have reach during your turn."), "Goblin");
    // A line about something else says nothing about this one.
    assert_eq!(
        affected("Sacrifice CARDNAME: Goblin creatures get +1/+0."),
        "Goblin"
    );
}

/// "Destroy target Goblin. Goblin creatures you control get +1/+0": the noun
/// belongs to the selector that has it.
#[test]
fn a_selector_that_has_the_noun_takes_its_phrase() {
    let script = parse(&creature(
        "A:AB$ Destroy | Cost$ T | ValidTgts$ Goblin | SubAbility$ Rally | SpellDescription$ Destroy target Goblin. Goblin creatures you control get +1/+0 until end of turn.\n\
         SVar:Rally:DB$ PumpAll | ValidCards$ Creature.Goblin+YouCtrl | NumAtt$ +1",
    ));
    assert_eq!(param(&script.rules[0].1, "ValidTgts"), Some("Goblin"));
}

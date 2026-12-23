//! The noun a selector leaves out ([`super::super::printed_creature`]).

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

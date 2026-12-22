//! Unit tests for a granted trigger whose body the script names a second time
//! in `AddAbility$`, on made-up scripts.

use super::*;

fn script(abilities: &str) -> String {
    format!(
        "Name:Drill Yard\nManaCost:2 R\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl{abilities} | AddTrigger$ Charge\n\
         SVar:Charge:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Swell\n\
         SVar:Swell:AB$ PutCounter | Cost$ 2 | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1\n\
         SVar:Study:AB$ Draw | Cost$ 2 T | NumCards$ 1"
    )
}

/// The creatures have the trigger and no activated ability with its body.
#[test]
fn the_body_of_a_granted_trigger_is_no_second_ability() {
    let named_twice = read(&script(" | AddAbility$ Swell"));
    let once = read(&script(""));
    assert_eq!(named_twice.abilities, once.abilities);
    assert_eq!(named_twice.statics, once.statics);
    let written = format!("{}{}", once.statics, once.abilities.join(" "));
    assert!(written.contains("GrantTriggered"), "{written}");
    assert!(!written.contains("GrantActivated"), "{written}");
}

/// Any other name beside it is an ability of its own.
#[test]
fn another_ability_beside_it_is_still_granted() {
    let body = read(&script(" | AddAbility$ Swell & Study"));
    let written = format!("{}{}", body.statics, body.abilities.join(" "));
    assert_eq!(written.matches("GrantActivated").count(), 1, "{written}");
    assert!(written.contains("Effect::draw(1)"), "{written}");
}

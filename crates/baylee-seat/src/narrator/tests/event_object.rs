//! A stack ability that is about an object without targeting it.

use super::*;
use baylee_core::ids::{AbilityRef, DamageSourceRef};
use baylee_view::{RulesFace, StackItem, TargetRef};

/// An ability of `card`'s on the stack, number `index` of its abilities,
/// from `source` and carrying `about` as its targets, as the host shows it.
fn ability(slot: u32, source: u32, card: &str, index: u32, about: u32) -> PublicObject {
    let card = identity(card).index;
    let mut object = token(slot, 0, "", 0, 0);
    object.stack_item = Some(StackItem::Ability {
        source: id(source),
        ability: Some(AbilityRef::new(card, index)),
        text: None,
        rules: (index != AbilityRef::SYNTHETIC).then_some(RulesFace { card, face: 0 }),
        token: None,
    });
    object.targets = vec![TargetRef::Object(DamageSourceRef {
        object: id(about),
        version: 0,
    })];
    object
}

fn stack_line(object: PublicObject) -> String {
    let (mut view, log) = board();
    let slot = object.id.slot();
    view.stack.push(object);
    let request = request(view.clone(), priority(&view), log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    wake.text
        .lines()
        .find(|line| line.trim_start().starts_with(&format!("#{slot} ")))
        .unwrap_or_else(|| panic!("#{slot} is on the stack:\n{}", wake.text))
        .to_string()
}

/// "The same number and kind of counters": which they are, on the ability's
/// row and in the question it asks.
#[test]
fn an_ability_about_counters_names_them() {
    let mut object = ability(137, 23, "Young Wolf", 0, 23);
    object.counters = vec![baylee_view::CounterEntry {
        kind: baylee_view::CounterKind::MINUS_ONE,
        count: 3,
    }];
    let line = stack_line(object.clone());
    assert!(line.ends_with(" · about 3 -1/-1 counters"), "{line}");
    let (mut view, log) = board();
    view.stack.push(object);
    let pending = Pending::YesNo {
        player: ME,
        prompt: baylee_engine::choice::YesNoPrompt::MayDo,
        source: None,
    };
    let request = request(view, pending, log);
    let wake = Narrator::new(&request.context).wake(&request, &[], None);
    let words = "Do what the ability says you may do (3 -1/-1 counters)?";
    assert!(wake.text.contains(words), "{}", wake.text);
}

#[test]
fn a_granted_miracle_trigger_names_what_it_allows() {
    let mut object = token(135, 0, "Stifle", 0, 0);
    object.stack_item = Some(StackItem::Ability {
        source: id(93),
        ability: Some(AbilityRef::new(
            identity("Stifle").index,
            AbilityRef::MIRACLE,
        )),
        text: None,
        rules: None,
        token: None,
    });
    let line = stack_line(object);
    assert!(
        line.contains("Miracle. You may cast the revealed card for its miracle cost."),
        "{line}"
    );
}

/// NEW-17: Spirit Shackle's "put a -0/-2 counter on it" is about the
/// enchanted creature that became tapped, which the card's script binds as
/// `TargetSpec::EventObject`; exalted's "that creature" the same; undying
/// returns the card that died (a rule's own trigger). None of them targets
/// (CR 115.1), and the stack line said "targets", so models reported them
/// as targeting (agy attempts 9 and 108, codex attempt 145).
#[test]
fn an_ability_about_its_event_object_does_not_say_it_targets() {
    // Spirit Shackle #98 on Prodigal Sorcerer #31: its second ability.
    let shackle = stack_line(ability(130, 98, "Spirit Shackle", 1, 31));
    // Ignoble Hierarch #43's exalted, for the Llanowar Elves #30.
    let exalted = stack_line(ability(131, 43, "Ignoble Hierarch", 1, 30));
    // Young Wolf #23's undying, for Young Wolf #23.
    let undying = stack_line(ability(132, 23, "Young Wolf", AbilityRef::SYNTHETIC, 23));
    for line in [&shackle, &exalted, &undying] {
        assert!(line.contains(" · about "), "{line}");
        assert!(line.contains("(not a target)"), "{line}");
        assert!(!line.contains("targets"), "{line}");
    }
    // Prodigal Sorcerer's "deals 1 damage to any target" targets.
    let pinger = stack_line(ability(133, 31, "Prodigal Sorcerer", 0, 45));
    assert!(pinger.contains(" · targets "), "{pinger}");
}

/// #17: a ward trigger on the stack, as the host sends it, about the spell
/// that targeted its permanent (#77 here). Sheltered by Ghosts' granted ward
/// on Optimistic Scavenger #23 reads the Aura's sentence and names the Aura,
/// and Roaming Throne #24's printed ward reads its own "Ward {2}"; neither
/// says it targets the spell (CR 702.21a: "counter that spell or ability"
/// targets nothing), nor reads the Scavenger's Eerie as its text.
#[test]
fn a_ward_trigger_reads_its_own_sentence_and_does_not_target_the_spell() {
    let scavenger = identity("Optimistic Scavenger").index;
    let sheltered = identity("Sheltered by Ghosts").index;
    let throne = identity("Roaming Throne").index;
    let ward = |slot, source, ability, rules, text: (u8, u8)| {
        let mut object = token(slot, 0, "", 0, 0);
        object.stack_item = Some(StackItem::Ability {
            source: id(source),
            ability: Some(AbilityRef::new(ability, AbilityRef::SYNTHETIC)),
            text: Some(baylee_view::StackText {
                face: 0,
                line: text.0,
                of: text.1,
            }),
            rules: Some(RulesFace {
                card: rules,
                face: 0,
            }),
            token: None,
        });
        object.targets = vec![TargetRef::Object(DamageSourceRef {
            object: id(77),
            version: 0,
        })];
        object
    };
    let granted = stack_line(ward(135, 23, scavenger, sheltered, (2, 3)));
    assert!(
        granted.contains("granted by Sheltered by Ghosts"),
        "{granted}"
    );
    assert!(
        granted.contains("\"Enchanted creature gets +1/+0 and has lifelink and ward {2}.\""),
        "{granted}"
    );
    let printed = stack_line(ward(136, 24, throne, throne, (0, 4)));
    assert!(printed.contains(": \"Ward {2}\""), "{printed}");
    assert!(!printed.contains("granted by"), "{printed}");
    for line in [&granted, &printed] {
        assert!(line.contains("(not a target)"), "{line}");
        assert!(!line.contains("targets"), "{line}");
        assert!(!line.contains("Eerie"), "{line}");
    }
}

/// A token's own keyword trigger (a Monk token's prowess) reaches the view
/// with no ability handle at all, because the token has no card to name. It
/// is still the rule's trigger about its own source (CR 702.108a), and said
/// "targets Monk #124" where the card's own prowess said "(not a target)".
#[test]
fn a_tokens_keyword_trigger_about_itself_does_not_say_it_targets() {
    let mut object = ability(134, 124, "Young Wolf", AbilityRef::SYNTHETIC, 124);
    object.stack_item = Some(StackItem::Ability {
        source: id(124),
        ability: None,
        text: None,
        rules: None,
        token: None,
    });
    let line = stack_line(object);
    assert!(line.contains("(not a target)"), "{line}");
    assert!(!line.contains("targets"), "{line}");
}

//! Unit tests for reading "is put into a graveyard from anywhere", on made-up
//! scripts.

use super::*;

/// A made-up permanent with one trigger into the graveyard and what it does.
fn watcher(trigger: &str) -> String {
    format!(
        "Name:Watcher\nManaCost:1 B\nTypes:Creature Zombie\nPT:1/1\n\
         T:Mode$ ChangesZone | Destination$ Graveyard | {trigger} | Execute$ TrigGain\n\
         SVar:TrigGain:DB$ GainLife | LifeAmount$ 2"
    )
}

fn refused(trigger: &str) -> String {
    let parsed = parse(&watcher(trigger));
    assert!(transcode(&parsed, &cats(), None).is_none(), "{trigger}");
    refusal_reason(&parsed, &cats(), None).expect("a reason")
}

#[test]
fn a_watcher_reads_the_card_in_its_owners_graveyard() {
    let body = read(&watcher(
        "Origin$ Any | ValidCard$ Card.Black+!token+OppOwn | TriggerZones$ Battlefield",
    ));
    assert_eq!(
        body.abilities,
        [
            "triggered!(Trigger::PutIntoGraveyard { origin: None, filter: &TRIGGER1 }, \
          &[Effect::gain_life(2)])"
        ]
    );
    assert!(
        body.statics
            .contains("Filter::OwnedBy(PlayerRel::EachOpponent)")
            && !body.statics.contains("IsToken"),
        "the trigger sees cards alone: {}",
        body.statics
    );
}

#[test]
fn from_a_library_needs_no_word_about_tokens() {
    let body = read(&watcher(
        "Origin$ Library | ValidCard$ Land.YouCtrl | TriggerZones$ Battlefield",
    ));
    assert!(
        body.statics.contains("Filter::OwnedByYou"),
        "a card in a graveyard is its owner's: {}",
        body.statics
    );
    assert!(
        body.abilities[0].starts_with(
            "triggered!(Trigger::PutIntoGraveyard { origin: Some(ZoneRef::Library), filter: &TRIGGER"
        ),
        "{:?}",
        body.abilities
    );
}

#[test]
fn the_card_itself_triggers_in_the_graveyard() {
    for (origin, from) in [("Any", "None"), ("Library", "Some(ZoneRef::Library)")] {
        let body = read(&watcher(&format!(
            "Origin$ {origin} | ValidCard$ Card.Self"
        )));
        assert_eq!(
            body.abilities,
            [format!(
                "triggered!(Trigger::PutIntoGraveyard {{ origin: {from}, filter: &Filter::This }}, \
                 &[Effect::gain_life(2)], zone = TriggerZone::Graveyard)"
            )]
        );
    }
}

#[test]
fn a_card_that_watches_from_the_graveyard_keeps_its_zone() {
    let body = read(&watcher(
        "Origin$ Any | ValidCard$ Land.!token | TriggerZones$ Graveyard",
    ));
    assert_eq!(
        body.abilities,
        [
            "triggered!(Trigger::PutIntoGraveyard { origin: None, filter: &Filter::LAND }, \
          &[Effect::gain_life(2)], zone = TriggerZone::Graveyard)"
        ]
    );
}

#[test]
fn what_the_trigger_cannot_say_is_refused_by_name() {
    assert_eq!(
        refused("Origin$ Any | ValidCard$ Creature.OppOwn | TriggerZones$ Battlefield"),
        "a token put into a graveyard from anywhere"
    );
    assert_eq!(
        refused("Origin$ Any | ValidCard$ Card.Self | TriggerZones$ Battlefield"),
        "a card's own way to the graveyard, seen from the battlefield"
    );
    assert_eq!(
        refused("Origin$ Any | ValidCard$ Card.Self,Zombie.!token | TriggerZones$ Battlefield"),
        "this card or another put into a graveyard"
    );
    assert_eq!(
        refused("Origin$ Hand | ValidCard$ Card.YouOwn | TriggerZones$ Battlefield"),
        "trigger on a move from Hand to Graveyard"
    );
}

#[test]
fn the_player_who_controlled_the_card_is_refused() {
    let parsed = parse(
        "Name:Watcher\nManaCost:1 B\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.!token+OppOwn | TriggerZones$ Battlefield | Execute$ TrigLose\n\
         SVar:TrigLose:DB$ LoseLife | Defined$ TriggeredCardController | LifeAmount$ 1",
    );
    assert!(transcode(&parsed, &cats(), None).is_none());
    assert_eq!(
        refusal_reason(&parsed, &cats(), None).as_deref(),
        Some("the controller of a card put into a graveyard")
    );
}

/// Only the body this trigger runs counts: another trigger of the card may
/// name the player who controlled it.
#[test]
fn another_trigger_of_the_card_may_name_its_controller() {
    let body = read(
        "Name:Wurm\nManaCost:2 G\nTypes:Creature Wurm\nPT:5/5\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ TrigLose\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ TrigGain\n\
         SVar:TrigLose:DB$ LoseLife | Defined$ TriggeredCardController | LifeAmount$ 1\n\
         SVar:TrigGain:DB$ GainLife | Defined$ You | LifeAmount$ 2",
    );
    assert_eq!(body.abilities.len(), 2);
    assert!(
        body.abilities[1].contains("Trigger::PutIntoGraveyard"),
        "{:?}",
        body.abilities
    );
}

/// "You may have this become a copy of that card" is one decision, though
/// the script has it on the trigger and on the line it runs.
#[test]
fn a_may_said_twice_is_asked_once() {
    let body = read(
        "Name:Mastermind\nManaCost:1 U\nTypes:Creature Shapeshifter\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Graveyard | ValidCard$ Creature.!token+OppOwn | TriggerZones$ Battlefield | Execute$ TrigCopy | OptionalDecider$ You\n\
         SVar:TrigCopy:DB$ Clone | Defined$ TriggeredCardLKICopy | Optional$ True\n\
         Oracle:Whenever a creature card comes there, you may have this creature become a copy of that card.",
    );
    assert_eq!(
        body.abilities[0].matches("Effect::MayDo").count(),
        1,
        "{:?}",
        body.abilities
    );
}

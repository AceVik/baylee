//! Unit tests for "exile that card" about the card a trigger's event put into
//! a graveyard, on made-up scripts.

use super::*;

const EXILE: &str = "Effect::ExileEventCardFromGraveyard";

fn script(trigger: &str, bodies: &str) -> String {
    format!(
        "Name:Pit\nManaCost:B\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Destination$ Graveyard | TriggerZones$ Battlefield | {trigger} | Execute$ Bury\n\
         SVar:Bury:{bodies}"
    )
}

fn refuses(text: &str) -> bool {
    transcode(&parse(text), &cats(), None).is_none()
}

#[test]
fn the_card_that_was_buried_is_exiled() {
    for (trigger, word) in [
        (
            "Origin$ Any | ValidCard$ Card.!token+Other",
            "TriggeredCardLKICopy",
        ),
        (
            "Origin$ Battlefield | ValidCard$ Creature.OppCtrl",
            "TriggeredNewCardLKICopy",
        ),
        (
            "Origin$ Library | ValidCard$ Card.OppOwn",
            "TriggeredNewCard",
        ),
    ] {
        let body = read(&script(
            trigger,
            &format!("DB$ ChangeZone | Defined$ {word} | Origin$ Graveyard | Destination$ Exile"),
        ));
        assert!(
            body.abilities[0].contains(&format!("&[{EXILE}]")),
            "{trigger}: {:?}",
            body.abilities
        );
    }
}

#[test]
fn it_stands_in_a_chain_at_either_end() {
    let first = read(&script(
        "Origin$ Battlefield | ValidCard$ Creature.OppCtrl",
        "DB$ ChangeZone | Defined$ TriggeredCard | Origin$ Graveyard | Destination$ Exile | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 1",
    ));
    assert!(
        first.abilities[0].contains(&format!("&[{EXILE}, Effect::")),
        "{:?}",
        first.abilities
    );
    let last = read(&script(
        "Origin$ Battlefield | ValidCard$ Creature.OppCtrl",
        "DB$ GainLife | LifeAmount$ 1 | SubAbility$ Gone\n\
         SVar:Gone:DB$ ChangeZone | Defined$ TriggeredCard | Origin$ Graveyard | Destination$ Exile",
    ));
    assert!(
        last.abilities[0].contains(&format!(", {EXILE}]")),
        "{:?}",
        last.abilities
    );
}

/// "You may exile it. If you do, create a token that's a copy of that card":
/// one question, and the copy is of the card in exile.
#[test]
fn you_may_exile_it_and_copy_that_card() {
    let body = read(&script(
        "Origin$ Battlefield | ValidCard$ Creature.!token+YouCtrl | OptionalDecider$ You",
        "DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ Copy\n\
         SVar:Copy:DB$ CopyPermanent | Defined$ Remembered | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True",
    ));
    let ability = &body.abilities[0];
    assert!(
        ability.contains(&format!(
            "Effect::MayDo {{ effects: &[{EXILE}, Effect::CreateTokenCopy {{ target: TargetSpec::EventObject"
        )),
        "{ability}"
    );
    assert_eq!(ability.matches("Effect::MayDo").count(), 1, "{ability}");
}

/// Without a "may" the card can be gone, and then there is nothing to copy.
#[test]
fn remembering_without_a_may_is_refused() {
    assert!(refuses(&script(
        "Origin$ Battlefield | ValidCard$ Creature.!token+YouCtrl",
        "DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ Copy\n\
         SVar:Copy:DB$ CopyPermanent | Defined$ Remembered",
    )));
}

/// "A copy of that creature" is the creature as it died, and the event's
/// object is the card in exile by then, which is not the same when the
/// creature was a copy of another or had its back face up. Only the printed
/// sentence says that the dead creature is meant, and these scripts print
/// none (`lane_zones_b.rs` has the one that does).
#[test]
fn a_copy_of_what_died_is_refused_without_the_sentence() {
    for remember in ["", " | RememberChanged$ True"] {
        assert!(refuses(&script(
            "Origin$ Battlefield | ValidCard$ Creature.!token+YouCtrl | OptionalDecider$ You",
            &format!(
                "DB$ ChangeZone | Defined$ TriggeredNewCardLKICopy | Origin$ Graveyard | \
                 Destination$ Exile{remember} | SubAbility$ Copy\n\
                 SVar:Copy:DB$ CopyPermanent | Defined$ TriggeredCardLKICopy"
            ),
        )));
    }
}

/// The effect links nothing, so a card that later returns "the cards exiled
/// with" it exiles them the linked way.
#[test]
fn a_card_that_asks_for_them_later_links_them() {
    let body = read(&format!(
        "{}\nA:AB$ ChangeZoneAll | Cost$ 4 T | ChangeType$ Card.ExiledWithSource | Origin$ Exile | Destination$ Hand\n\
         Oracle:Put every card exiled with Pit into its owner's hand.",
        script(
            "Origin$ Library | ValidCard$ Card.YouOwn",
            "DB$ ChangeZone | Defined$ TriggeredCard | Origin$ Graveyard | Destination$ Exile",
        )
    ));
    let written = body.abilities.join(" ");
    assert!(
        written.contains("Effect::exile_linked(TargetSpec::EventObject)"),
        "{written}"
    );
    assert!(!written.contains(EXILE), "{written}");
}

#[test]
fn a_card_pays_with_itself_when_it_is_milled() {
    let body = read(
        "Name:Chill\nManaCost:B\nTypes:Sorcery\n\
         A:SP$ GainLife | LifeAmount$ 3\n\
         T:Mode$ ChangesZone | Origin$ Library | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ Thaw | OptionalDecider$ You\n\
         SVar:Thaw:AB$ GainLife | Cost$ ExileAnyGrave<1/Card.TriggeredCard> | LifeAmount$ 2",
    );
    let ability = body
        .abilities
        .iter()
        .find(|ability| ability.contains("Trigger::PutIntoGraveyard"))
        .expect("the milled card's own trigger");
    assert!(
        ability.contains(&format!("Effect::MayDo {{ effects: &[{EXILE}, Effect::")),
        "{ability}"
    );
    assert_eq!(ability.matches("Effect::MayDo").count(), 1, "{ability}");
}

//! Unit tests for the filter words about damage dealt to a player this turn
//! and about toxic, on made-up scripts.

use super::*;

#[test]
fn who_dealt_damage_to_you_is_a_target() {
    let body = read(
        "Name:Answer\nManaCost:W\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Creature.dealtDamageToYouThisTurn | Origin$ Battlefield | Destination$ Exile",
    );
    assert!(
        body.statics
            .contains("Filter::DealtDamageToPlayerThisTurn(PlayerRel::You)"),
        "{}",
        body.statics
    );
}

#[test]
fn a_creature_asks_about_its_own_damage_to_an_opponent() {
    let body = read(
        "Name:Outlaw\nManaCost:B B\nTypes:Creature Rogue\nPT:1/1\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | IsPresent$ Card.Self+dealtDamageToOppThisTurn | Execute$ TrigGrow\n\
         SVar:TrigGrow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    let written = format!("{}{}", body.statics, body.abilities.join(" "));
    assert!(
        written.contains("Filter::DealtDamageToPlayerThisTurn(PlayerRel::EachOpponent)"),
        "{written}"
    );
}

#[test]
fn a_card_in_a_graveyard_has_dealt_no_damage_and_the_word_is_refused() {
    let parsed = parse(
        "Name:Return\nManaCost:B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | ValidTgts$ Creature.dealtDamageToYouThisTurn+YouOwn | Origin$ Graveyard | Destination$ Hand",
    );
    assert!(transcode(&parsed, &cats(), None).is_none());
}

#[test]
fn with_and_without_toxic() {
    for (word, filter) in [
        ("withToxic", "Filter::HasToxic"),
        ("withoutToxic", "Filter::Not(&Filter::HasToxic)"),
    ] {
        let body = read(&format!(
            "Name:Sweep\nManaCost:B B\nTypes:Sorcery\nA:SP$ DestroyAll | ValidCards$ Creature.{word}"
        ));
        assert!(
            body.abilities[0].contains(filter),
            "{word}: {:?}",
            body.abilities
        );
    }
}

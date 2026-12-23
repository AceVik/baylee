//! Unit tests for `K:Teamwork` and for the count of subtypes, on made-up
//! scripts.

use super::*;

fn refusal(script: &str) -> bool {
    transcode(&parse(script), &cats(), None).is_none()
}

const FRAME: &str = "Name:Effort\nManaCost:1 R\nTypes:Instant\nK:Teamwork:3\n";

#[test]
fn teamwork_is_the_optional_cost_of_its_face() {
    let body = read(&format!(
        "{FRAME}A:SP$ GainLife | LifeAmount$ X\nSVar:X:Count$Teamwork.5.1"
    ));
    assert_eq!(
        body.optional_cost.as_deref(),
        Some("Some(cost!(Teamwork(3)))")
    );
    let text = format!("{}{}", body.statics, body.abilities.join(" "));
    assert!(text.contains("Condition::OptionalCostPaid"), "{text}");
    assert!(text.contains("(5)") && text.contains("(1)"), "{text}");
}

/// The condition of one instruction, both ways round.
#[test]
fn an_instruction_asks_whether_the_spell_was_cast_using_teamwork() {
    for (compare, negated) in [("", false), (" | ConditionCompare$ EQ0", true)] {
        let body = read(&format!(
            "{FRAME}A:SP$ GainLife | LifeAmount$ 1 | SubAbility$ More\n\
             SVar:More:DB$ Draw | ConditionZone$ Stack | ConditionPresent$ Card.Self+Teamwork{compare}"
        ));
        let text = format!("{}{}", body.statics, body.abilities.join(" "));
        assert!(text.contains("OptionalCostPaid"), "{text}");
        assert_eq!(
            text.contains("Condition::Not(&Condition::OptionalCostPaid)")
                || text.contains("then: &[], otherwise"),
            negated,
            "{text}"
        );
    }
}

/// Nothing asks a card without the keyword, or a face that has another
/// optional cost already.
#[test]
fn what_teamwork_does_not_cover_is_refused() {
    assert!(refusal(
        "Name:Alone\nManaCost:1 R\nTypes:Instant\nA:SP$ GainLife | LifeAmount$ X\nSVar:X:Count$Teamwork.5.1"
    ));
    assert!(refusal(&format!(
        "{FRAME}K:Teamwork:2\nA:SP$ GainLife | LifeAmount$ 1"
    )));
    assert!(refusal(
        "Name:Ground\nManaCost:no cost\nTypes:Land\nK:Teamwork:3\nA:AB$ Mana | Cost$ T | Produced$ C"
    ));
}

#[test]
fn choose_both_instead_is_the_price_of_all_modes() {
    let body = read(&format!(
        "{FRAME}A:SP$ Charm | Choices$ Gain,Card | CharmNum$ X\n\
         SVar:X:Count$Teamwork.2.1\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 3\n\
         SVar:Card:DB$ Draw"
    ));
    assert_eq!(body.entwine.as_deref(), Some("Some(cost!(Teamwork(3)))"));
    assert_eq!(body.optional_cost, None);
}

#[test]
fn teamwork_may_give_the_timing_of_an_instant() {
    let script = |valid: &str| {
        format!(
            "Name:Dash\nManaCost:2 U\nTypes:Sorcery\nK:Teamwork:3\n\
             S:Mode$ CastWithFlash | ValidCard$ {valid} | ValidSA$ Spell.Teamwork | EffectZone$ All | Caster$ You\n\
             A:SP$ Draw"
        )
    };
    assert!(read(&script("Card.Self")).optional_cost_grants_flash);
    assert!(refusal(&script("Card")), "another card's spell");
}

#[test]
fn the_two_watchers_of_teamwork() {
    let watcher = |line: &str| {
        let body = read(&format!(
            "Name:Watcher\nManaCost:W\nTypes:Creature Human\nPT:2/1\n\
             T:{line} | Execute$ Gain\nSVar:Gain:DB$ GainLife | LifeAmount$ 1"
        ));
        format!("{}{}", body.statics, body.abilities.join(" "))
    };
    let tapped = watcher("Mode$ Taps | ValidCard$ Card.Self | Teamwork$ True");
    assert!(
        tapped.contains("Trigger::TappedForTeamwork(&Filter::This)"),
        "{tapped}"
    );
    let cast = watcher(
        "Mode$ SpellCast | ValidSA$ Spell.Teamwork | ValidActivatingPlayer$ You | TriggerZones$ Battlefield",
    );
    assert!(
        cast.contains("Trigger::SpellCast(")
            && cast.contains("Filter::CastUsingTeamwork")
            && cast.contains("Filter::ControlledByYou"),
        "{cast}"
    );
}

/// A pump, a mana ability and a cost reduction each count subtypes.
#[test]
fn subtypes_among_permanents_are_counted_by_kind() {
    for (line, count, kind) in [
        (
            "A:AB$ Pump | Cost$ T | ValidTgts$ Creature | NumAtt$ +X",
            "Creature.YouCtrl$CreatureType",
            "SubtypeKind::Creature",
        ),
        (
            "A:AB$ Mana | Cost$ T | Produced$ Any | Amount$ X",
            "Creature.YouCtrl$CreatureType",
            "SubtypeKind::Creature",
        ),
        (
            "A:AB$ GainLife | Cost$ T | LifeAmount$ X",
            "Planeswalker.YouCtrl$PlaneswalkerType",
            "SubtypeKind::Planeswalker",
        ),
    ] {
        let body = read(&format!(
            "Name:Tally\nManaCost:2\nTypes:Artifact\n{line}\nSVar:X:Count$Valid {count}"
        ));
        let text = format!("{}{}", body.statics, body.abilities.join(" "));
        assert!(
            text.contains(&format!("Amount::SubtypesAmong {{ kind: {kind}")),
            "{line}: {text}"
        );
    }
}

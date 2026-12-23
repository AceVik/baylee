//! Gains with no printed end and who sacrifices what follows them
//! ([`super::super::copy_haste`], [`super::super::unended_gains`],
//! [`super::super::delayed_sacrifice`]).

use super::read;

fn said(lines: &str) -> String {
    read(&format!(
        "Name:Ledger Keeper\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n{lines}"
    ))
    .abilities
    .join("\n")
}

/// One ability that copies a creature, printed as `oracle`.
fn copies(oracle: &str, haste: &str) -> String {
    said(&format!(
        "A:AB$ CopyPermanent | Cost$ T | ValidTgts$ Creature | {haste} | AtEOT$ Sacrifice | SpellDescription$ {oracle}\nOracle:{oracle}"
    ))
}

#[test]
fn a_copied_token_keeps_a_haste_that_is_not_printed_to_end() {
    let text = copies(
        "{T}: Create a token that's a copy of target creature. It gains haste. Sacrifice it at the beginning of the next end step.",
        "PumpKeywords$ Haste",
    );
    assert!(text.contains("haste_until_eot: false"), "{text}");
    assert!(
        text.contains("keywords: KeywordSet::HASTE, duration: Duration::Indefinitely"),
        "{text}"
    );
    let ends = copies(
        "{T}: Create a token that's a copy of target creature. It gains haste until end of turn.",
        "PumpKeywords$ Haste | PumpDuration$ EOT",
    );
    assert!(ends.contains("haste_until_eot: true"), "{ends}");
    assert!(!ends.contains("Duration::Indefinitely"), "{ends}");
    // The end is printed and the line has no parameter for it.
    let left_out = copies(
        "{T}: Create a token that's a copy of target creature. It gains haste until end of turn.",
        "PumpKeywords$ Haste",
    );
    assert_eq!(left_out, ends);
}

/// "It gains haste and "When this token dies, draw a card."": the ability
/// comes from another line than the copy and lasts as long.
#[test]
fn an_ability_gained_with_the_haste_lasts_as_long() {
    let oracle = "{T}: Create a token that's a copy of target creature. It gains haste and \"When this token dies, draw a card.\" Sacrifice it at the beginning of the next end step.";
    let text = said(&format!(
        "A:AB$ CopyPermanent | Cost$ T | ValidTgts$ Creature | PumpKeywords$ Haste | RememberTokens$ True | AtEOT$ Sacrifice | SubAbility$ Teach | SpellDescription$ {oracle}\n\
         SVar:Teach:DB$ Animate | Defined$ Remembered | Triggers$ Falls | SubAbility$ Done\n\
         SVar:Falls:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ Learn | TriggerDescription$ When this token dies, draw a card.\n\
         SVar:Learn:DB$ Draw\n\
         SVar:Done:DB$ Cleanup | ClearRemembered$ True\nOracle:{oracle}"
    ));
    assert!(text.contains("Modifier::GrantTriggered"), "{text}");
    assert!(!text.contains("UntilEndOfTurn"), "{text}");
}

/// Every target is sacrificed, each by a trigger of its own, and what they
/// became does not end with the turn.
#[test]
fn several_targets_that_become_creatures_are_all_sacrificed() {
    let oracle = "When this creature enters, any number of target artifacts you control become 3/3 artifact creatures. Sacrifice them at the beginning of the next end step.";
    let text = said(&format!(
        "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Wake | TriggerDescription$ {oracle}\n\
         SVar:Wake:DB$ Animate | ValidTgts$ Artifact.YouCtrl | TargetMin$ 0 | TargetMax$ All | Power$ 3 | Toughness$ 3 | Types$ Creature | AtEOT$ Sacrifice\n\
         SVar:All:Count$Valid Artifact.YouCtrl\nOracle:{oracle}"
    ));
    assert!(text.contains("TriggerRemember::EachTarget"), "{text}");
    assert!(!text.contains("UntilEndOfTurn"), "{text}");
    assert!(!text.contains("Effect::SacrificeEvent"), "{text}");
}

/// "Sacrifice that creature" is said to the ability's controller.
#[test]
fn who_is_told_to_sacrifice_is_who_controls_the_ability() {
    let lines = |oracle: &str| {
        said(&format!(
            "A:AB$ Pump | Cost$ T | ValidTgts$ Creature.YouCtrl | NumAtt$ +1 | AtEOT$ Sacrifice | SpellDescription$ {oracle}\nOracle:{oracle}"
        ))
    };
    let you = lines(
        "{T}: Target creature you control gets +1/+0 until end of turn. Sacrifice that creature at the beginning of the next end step.",
    );
    assert!(
        you.contains("Effect::SacrificeObject { target: TargetSpec::EventObject }"),
        "{you}"
    );
    let its_controller = lines(
        "{T}: Target creature you control gets +1/+0 until end of turn. Its controller sacrifices it at the beginning of the next end step.",
    );
    assert!(
        its_controller.contains("Effect::SacrificeEvent"),
        "{its_controller}"
    );
}

/// The copy of a card on its way from a graveyard into exile or onto the
/// battlefield keeps its haste like any other.
#[test]
fn a_copied_card_from_a_graveyard_keeps_its_haste_too() {
    let copy = |oracle: &str| {
        said(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Take | TriggerDescription$ {oracle}\n\
             SVar:Take:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Creature.YouOwn | RememberChanged$ True | SubAbility$ Copy\n\
             SVar:Copy:DB$ CopyPermanent | Defined$ Remembered | PumpKeywords$ Haste | SubAbility$ Done\n\
             SVar:Done:DB$ Cleanup | ClearRemembered$ True\nOracle:{oracle}"
        ))
    };
    let kept = copy(
        "When CARDNAME enters, exile target creature card from your graveyard. Create a token that's a copy of it. It gains haste.",
    );
    assert!(kept.contains("haste_until_eot: false"), "{kept}");
    assert!(
        kept.contains("keywords: KeywordSet::HASTE, duration: Duration::Indefinitely"),
        "{kept}"
    );
    let ends = copy(
        "When CARDNAME enters, exile target creature card from your graveyard. Create a token that's a copy of it. It gains haste until end of turn.",
    );
    assert!(ends.contains("haste_until_eot: true"), "{ends}");
    assert!(!ends.contains("Duration::Indefinitely"), "{ends}");
}

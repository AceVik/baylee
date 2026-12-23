//! What a script's `Effect` says ([`super::super::lane_mixed2_effects`]).

use super::lane_mixed2::{creature, refused, says, sorcery};

#[test]
fn an_emblem_goes_to_whom_the_card_names() {
    let emblem = |rest: &str| {
        sorcery(&format!(
            "A:SP$ Effect | Name$ Emblem — Ledger | {rest} | Triggers$ Toll | Duration$ Permanent\n\
             SVar:Toll:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Command | Execute$ Pay\n\
             SVar:Pay:DB$ LoseLife | Defined$ You | LifeAmount$ 2"
        ))
    };
    says(
        &emblem("ValidTgts$ Opponent | EffectOwner$ Targeted"),
        &[
            "Effect::CreateEmblemFor { who: PlayerRel::Chosen, abilities: &[triggered!(Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::You }",
        ],
    );
    says(
        &emblem("EffectOwner$ Player.Opponent"),
        &["Effect::CreateEmblemFor { who: PlayerRel::EachOpponent,"],
    );
    // No player was aimed at.
    refused(&emblem("EffectOwner$ Targeted"));
    refused(&emblem("ValidTgts$ Creature | EffectOwner$ Targeted"));
}

/// A creature with a damage redirection and the printed words of it.
fn shield(cost: &str, event: &str, to: &str, words: &str) -> String {
    format!(
        "{}\nOracle:{words}",
        creature(&format!(
            "A:AB$ Effect | Cost$ T | {cost} | ReplacementEffects$ Elsewhere\n\
             SVar:Elsewhere:Event$ DamageDone | {event} | ReplaceWith$ Turn | DamageTarget$ {to}\n\
             SVar:Turn:DB$ ReplaceEffect | VarName$ Affected | VarValue$ {to} | VarType$ Card"
        ))
    )
}

#[test]
fn damage_is_dealt_to_another() {
    let aimed = "ValidTgts$ Creature | RememberObjects$ Targeted";
    let all = "All damage that would be dealt to it this turn is dealt to target creature instead.";
    says(
        &shield(
            aimed,
            "ValidTarget$ Creature.EffectSource",
            "Remembered",
            all,
        ),
        &[
            "Effect::DealtInstead(&DealtInstead { from: DealtTo::Permanent(TargetSpec::ThisObject), by: DealtBy::Anything, combat_only: false, next: false, to: DealtInsteadTo::Target(TargetSpec::Object(&Filter::CREATURE)) })",
        ],
    );
    says(
        &shield(
            aimed,
            "ValidSource$ Creature.IsRemembered | ValidTarget$ You | IsCombat$ True",
            "ReplacedSourceController",
            "All combat damage it would deal to you this turn is dealt to its controller instead.",
        ),
        &[
            "from: DealtTo::You, by: DealtBy::Object(TargetSpec::Object(&Filter::CREATURE)), combat_only: true, next: false, to: DealtInsteadTo::ItsController",
        ],
    );
    // The card says "combat damage" and the line does not.
    refused(&shield(
        aimed,
        "ValidTarget$ Creature.EffectSource",
        "Remembered",
        "All combat damage that would be dealt to it this turn is dealt to target creature instead.",
    ));
    // It speaks of the next damage and the line of all of it.
    refused(&shield(
        aimed,
        "ValidTarget$ Creature.EffectSource",
        "Remembered",
        "The next time damage would be dealt to it this turn, it's dealt to target creature instead.",
    ));
    // Nobody was aimed at.
    refused(&shield(
        "RememberObjects$ Targeted",
        "ValidTarget$ Creature.EffectSource",
        "Remembered",
        all,
    ));
}

#[test]
fn a_land_is_lent_an_ability_until_the_card_is_cast() {
    let lend = |end: &str, may: &str| {
        creature(&format!(
            "A:AB$ Effect | Cost$ 2 ExileFromHand<1/CARDNAME> | ActivationZone$ Hand | ValidTgts$ Land | RememberObjects$ Targeted & Self | StaticAbilities$ Lent,May | Triggers$ Over | ImprintCards$ Self | Duration$ Permanent | ForgetOnMoved$ Exile\n\
             SVar:Lent:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ Card.IsRemembered+!IsImprinted | AddAbility$ Mana\n\
             SVar:Mana:AB$ Mana | Cost$ T | Produced$ C | Amount$ 2\n\
             SVar:May:Mode$ Continuous | {may} | Affected$ Card.IsImprinted+IsRemembered | AffectedZone$ Exile\n\
             SVar:Over:Mode$ SpellCast | ValidCard$ {end} | Execute$ Gone | Static$ True\n\
             SVar:Gone:DB$ ChangeZone | Origin$ Command | Destination$ Exile | Defined$ Self"
        ))
    };
    let itself = "Card.IsImprinted+IsRemembered+wasCastFromExile";
    says(
        &lend(itself, "MayPlay$ True"),
        &[
            "Effect::LendUntilCast { modifier: Modifier::GrantActivated {",
            "target = Some(TargetSpec::Object(&Filter::LAND))",
        ],
    );
    refused(&lend("Card.IsRemembered", "MayPlay$ True"));
    refused(&lend(
        itself,
        "MayPlay$ True | MayPlayWithoutManaCost$ True",
    ));
}

#[test]
fn a_player_does_not_untap_next_time() {
    let hold = |affected: &str, whose: &str| {
        sorcery(&format!(
            "A:SP$ Effect | ValidTgts$ Opponent | StaticAbilities$ Held | Triggers$ Over | Duration$ Permanent | RememberObjects$ Targeted\n\
             SVar:Held:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ {affected} | AddHiddenKeyword$ This card doesn't untap during your next untap step.\n\
             SVar:Over:Mode$ Phase | Phase$ Untap | ValidPlayer$ {whose} | TriggerZones$ Command | Static$ True | Execute$ Gone\n\
             SVar:Gone:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile"
        ))
    };
    says(
        &hold(
            "Creature.RememberedPlayerCtrl,Land.RememberedPlayerCtrl",
            "Player.IsRemembered",
        ),
        &["Effect::DontUntapNextUntap { who: PlayerRel::Chosen, filter: &"],
    );
    refused(&hold(
        "Creature.RememberedPlayerCtrl,Land",
        "Player.IsRemembered",
    ));
    refused(&hold("Creature.RememberedPlayerCtrl", "You"));
}

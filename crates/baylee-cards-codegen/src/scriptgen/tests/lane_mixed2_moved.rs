//! Later sentences about the card an earlier one moved
//! ([`super::super::lane_mixed2_moved`]).

use super::lane_mixed2::{creature, refused, says, sorcery};

const FORGETS: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn a_card_each_player_milled_may_be_cast() {
    let mill = |choices: &str| {
        sorcery(&format!(
            "A:SP$ Mill | Defined$ Player | NumCards$ 2 | RememberMilled$ True | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Pick | SubAbility$ Cast\n\
             SVar:Pick:DB$ ChooseCard | Defined$ You | Choices$ {choices} | ChoiceZone$ Graveyard | ImprintChosen$ True\n\
             SVar:Cast:DB$ Play | Valid$ Card.IsImprinted | ValidZone$ Graveyard | Amount$ All | ValidSA$ Spell | WithoutManaCost$ True | Optional$ True | SubAbility$ Forget\n\
             {FORGETS}"
        ))
    };
    says(
        &mill("Card.IsRemembered+nonLand+ControlledBy Remembered"),
        &[
            "Effect::Mill { target: PlayerRel::EachPlayer, amount: Amount::Fixed(2) }",
            "Effect::ForEachPlayer { players: PlayerRel::EachPlayer, effects: &[Effect::Play { source: PlaySource::Remembered, filter: &Filter::OwnedBy(PlayerRel::EventPlayer)",
        ],
    );
    // Any card of that graveyard, milled or not, is another wording.
    refused(&mill("Card.nonLand+ControlledBy Remembered"));
}

/// The creature that entered keeps the exiled card to itself.
#[test]
fn a_creature_gains_an_ability_about_the_card_that_was_exiled() {
    let teach = |gain: &str, watch: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | ValidCard$ Card.Self,Creature.YouCtrl | Origin$ Any | Destination$ Battlefield | Execute$ Away | TriggerZones$ Battlefield\n\
             SVar:Away:DB$ ChangeZone | ValidTgts$ Instant.YouOwn | TargetMin$ 0 | TargetMax$ 1 | Origin$ Graveyard | Destination$ Exile | RememberChanged$ True | SubAbility$ Gain\n\
             SVar:Gain:DB$ Animate | Defined$ TriggeredCardLKICopy | Triggers$ Watch | ConditionDefined$ Remembered | ConditionPresent$ Card | Duration$ Permanent{gain} | SubAbility$ Forget\n\
             SVar:Watch:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | {watch} | TriggerZones$ Battlefield | Execute$ Again\n\
             SVar:Again:DB$ Play | Defined$ Imprinted | ValidZone$ Exile | CopyCard$ True | ValidSA$ Spell | WithoutManaCost$ True | Optional$ True\n\
             {FORGETS}"
        ))
    };
    let knows = " | ImprintCards$ Remembered";
    says(
        &teach(knows, "CombatDamage$ True"),
        &[
            "Effect::CaptureAffected { first: &[Effect::exile(TargetSpec::CardInGraveyard(",
            "Effect::GrantAboutRemembered { target: TargetSpec::EventObject, ability: &GRANTED_TRIGGER_",
            "triggered!(Trigger::DealsCombatDamageToPlayer(&Filter::This), &[Effect::Play { source: PlaySource::OfGrant",
        ],
    );
    refused(&teach("", "CombatDamage$ True"));
}

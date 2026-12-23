//! Wordings of the lane "mixed2" about cards kept in exile
//! ([`super::super::lane_mixed2_kept`]).

use super::lane_mixed2::{creature, refused, says, sorcery};

const FORGETS: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";
const TWO: &str = "DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True";

#[test]
fn exiled_cards_are_playable_while_a_kind_is_controlled() {
    let hidden = |oracle: &str, holds: &str| {
        sorcery(&format!(
            "A:SP$ Dig | {TWO} | ExileFaceDown$ True | WithMayLook$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | StaticAbilities$ May | RememberObjects$ Remembered | ForgetOnMoved$ Exile | Duration$ Permanent | SubAbility$ Forget\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | {holds} | Affected$ Card.IsRemembered | AffectedZone$ Exile\n\
             SVar:N:Count$Valid Goblin.YouCtrl\n{FORGETS}\n\
             Oracle:{oracle}"
        ))
    };
    let printed =
        "Exile two cards face down. You may play them as long as you control a Goblin.";
    says(
        &hidden(printed, "CheckSVar$ N"),
        &[
            "Effect::ExileTopFaceDown { who: PlayerRel::You, count: Amount::Fixed(2), permission: ExilePermission::play(PlayWindow::WhileExiledIf(&Condition::",
            "subtypes::creature::GOBLIN",
        ],
    );
    // A card that names no face-down pile, and a count nobody knows.
    refused(&hidden("Exile two cards. You may play them.", "CheckSVar$ N"));
    refused(&hidden(printed, "CheckSVar$ Unheard"));
    // Another player's cards are not one's own to play by this rule.
    refused(&hidden(printed, "CheckSVar$ N | MayPlayPlayer$ Opponent"));
}

#[test]
fn a_card_in_exile_that_may_be_cast_says_the_same_about_itself() {
    let gains = |static_line: &str| {
        creature(&format!(
            "A:AB$ Dig | Cost$ T | {TWO} | SubAbility$ Gains\n\
             SVar:Gains:DB$ Animate | Defined$ Remembered | staticAbilities$ May | Duration$ Permanent | SubAbility$ Forget\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | EffectZone$ Exile | AffectedZone$ Exile | {static_line}\n\
             SVar:N:Count$ThisTurnCast_Card.YouCtrl\n{FORGETS}\n\
             Oracle:They have \"You may cast this card from exile as long as you have cast a spell this turn.\""
        ))
    };
    says(
        &gains("Affected$ Card.Self+nonLand | CheckSVar$ N"),
        &[
            "Effect::CaptureAffected { first: &[Effect::ExileTop { who: PlayerRel::You, count: Amount::Fixed(2) }]",
            "ExilePermission::cast(PlayWindow::WhileExiledIf(&Condition::AmountAtLeast(Amount::SpellsCastThisTurn(PlayerRel::You), 1)))",
        ],
    );
    // The first two sentences of a permission are read; a third is not.
    refused(&gains(
        "Affected$ Card.Self+nonLand | CheckSVar$ N | MayPlayWithFlash$ True",
    ));
    refused(&gains("Affected$ Card.Other | CheckSVar$ N"));
}

#[test]
fn only_the_creature_cards_among_them_are_castable() {
    says(
        &creature(&format!(
            "A:AB$ Dig | Cost$ T | {TWO} | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | UseImprinted$ True | RepeatCards$ Creature.IsRemembered | Zone$ Exile | RepeatSubAbility$ Gains | SubAbility$ Forget\n\
             SVar:Gains:DB$ Animate | Defined$ Imprinted | staticAbilities$ May | Duration$ Permanent\n\
             SVar:May:Mode$ Continuous | Affected$ Card.Self | AffectedZone$ Exile | EffectZone$ Exile | MayPlay$ True | IsPresent$ Goblin.YouCtrl\n{FORGETS}\n\
             Oracle:Creature cards among them gain \"You may cast this card from exile as long as you control a Goblin.\""
        )),
        &[
            "Effect::GrantRememberedExilePermission { filter: &Filter::CREATURE, permission: ExilePermission::cast(PlayWindow::WhileExiledIf(&Condition::",
            "subtypes::creature::GOBLIN",
        ],
    );
}

#[test]
fn a_milled_card_is_playable_this_turn() {
    let play = |zone: &str| {
        creature(&format!(
            "A:AB$ Mill | Cost$ T | Defined$ You | NumCards$ 1 | RememberMilled$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | RememberObjects$ RememberedCard | StaticAbilities$ May | SubAbility$ Forget | ExileOnMoved$ Graveyard,Exile\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | EffectZone$ Command | Affected$ Card.IsRemembered | AffectedZone$ {zone}\n{FORGETS}\n\
             Oracle:Mill a card. You may play it this turn."
        ))
    };
    says(
        &play("Graveyard,Exile"),
        &[
            "Effect::CaptureAffected { first: &[Effect::Mill",
            "Effect::PlayRemembered",
        ],
    );
    refused(&play("Library"));
}

#[test]
fn a_card_nobody_played_goes_to_the_graveyard() {
    let totem = |delayed: &str| {
        creature(&format!(
            "A:AB$ ChangeZone | Cost$ T | ValidTgts$ Opponent | Chooser$ You | Origin$ Library | Destination$ Exile | ChangeType$ Card | ChangeNum$ 1 | RememberChanged$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | StaticAbilities$ May | Duration$ UntilYourNextUpkeep | RememberObjects$ Remembered | ExileOnMoved$ Exile | SubAbility$ Later\n\
             SVar:May:Mode$ Continuous | Affected$ Card.IsRemembered | MayPlay$ True | AffectedZone$ Exile\n\
             SVar:Later:DB$ DelayedTrigger | Mode$ Phase | Phase$ Upkeep | {delayed} | RememberObjects$ Remembered | Execute$ Back | SubAbility$ Forget\n\
             SVar:Back:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | Destination$ Graveyard\n{FORGETS}\n\
             Oracle:Search target opponent's library for a card and exile it. Until your next upkeep, you may play that card."
        ))
    };
    says(
        &totem("ValidPlayer$ You | IsPresent$ Card.IsTriggerRemembered | PresentZone$ Exile"),
        &[
            "PlayWindow::UntilYourNextUpkeep",
            "Effect::AtStepIfStillExiled { step: DelayedStep::Upkeep, whose: Some(PlayerRel::You), effects: &[Effect::ReturnDelayedExileToGraveyard] }",
        ],
    );
    // In an upkeep of which player nobody knows.
    refused(&totem(
        "ValidPlayer$ Remembered | IsPresent$ Card.IsTriggerRemembered | PresentZone$ Exile",
    ));
}

#[test]
fn a_returned_creature_gets_a_counter_of_choice() {
    let back = |kinds: &str| {
        sorcery(&format!(
            "A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouCtrl | RememberChanged$ True | SubAbility$ Mark\n\
             SVar:Mark:DB$ PutCounter | Choices$ Creature.IsRemembered | CounterType$ {kinds} | CounterNum$ 1 | SubAbility$ Forget\n{FORGETS}\n\
             Oracle:Return target creature card from your graveyard to the battlefield. Put your choice of a flying or lifelink counter on it."
        ))
    };
    says(
        &back("Flying,Lifelink"),
        &[
            "Effect::ForEachRemembered { filter: &Filter::Any, effects: &[Effect::PutCounterChoice { target: TargetSpec::EventObject, choices: &[CounterKind::Flying, CounterKind::Lifelink], amount: Amount::Fixed(1) }] }",
        ],
    );
    refused(&back("Flying,Unheard"));
}

#[test]
fn a_spell_cast_from_a_graveyard_enters_as_its_other_face() {
    let turned = |cast_from: &str| {
        sorcery(&format!(
            "A:SP$ GainLife | LifeAmount$ 2 | SubAbility$ Away\n\
             SVar:Away:DB$ ChangeZone | Origin$ Stack | Destination$ Exile | RememberChanged$ True | ConditionDefined$ Self | ConditionPresent$ Card.{cast_from} | SubAbility$ Enter\n\
             SVar:Enter:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield | Transformed$ True | WithCountersType$ FINALITY | SubAbility$ Forget\n{FORGETS}\n\
             AlternateMode:DoubleFaced\n\
             Oracle:You gain 2 life. If this spell was cast from a graveyard, exile it, then put it onto the battlefield transformed under its owner's control with a finality counter on it."
        ))
    };
    says(
        &turned("wasCastFromGraveyard"),
        &[
            "Effect::IfCondition { condition: Condition::SourceCastFromZone(ZoneRef::Graveyard), then: &[Effect::MoveAndModify { subject: MoveSubject::Target(TargetSpec::ThisObject)",
            "owner_control: true",
            "face: Some(1)",
            "CounterKind::Finality",
        ],
    );
    refused(&turned("wasCastFromTheMoon"));
}

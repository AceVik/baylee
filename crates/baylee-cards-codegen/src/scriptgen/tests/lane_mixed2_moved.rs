//! Later sentences about the card an earlier one moved
//! ([`super::super::lane_mixed2_moved`]).

use super::lane_mixed2::{creature, refused, says, sorcery};

const FORGETS: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

/// Puts a creature card from the hand onto the battlefield, with `then` as the
/// steps behind it.
fn from_hand(first: &str, then: &str) -> String {
    format!(
        "{}\nOracle:You may put a creature card from your hand onto the battlefield. More is said of it.",
        sorcery(&format!(
            "A:SP$ ChangeZone | Hidden$ True | Origin$ Hand | Destination$ Battlefield | ChangeType$ Creature | {first} | SubAbility$ Quick\n\
             {then}\n{FORGETS}"
        ))
    )
}

const QUICK: &str = "SVar:Quick:DB$ Pump | Defined$ Remembered | KW$ Haste | Duration$ Permanent | SubAbility$ Later\n\
    SVar:Later:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | RememberObjects$ Remembered | Execute$ Under | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Forget";
const UNDER: &str = "SVar:Under:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Battlefield | Destination$ Library | LibraryPosition$ -1";

#[test]
fn a_creature_from_the_hand_is_hasty_and_goes_under_the_library() {
    says(
        &from_hand(
            "ChangeNum$ 1 | RememberChanged$ True",
            &format!("{QUICK}\n{UNDER}"),
        ),
        &[
            "Effect::ChooseCardEx { chooser: PlayerRel::You, zone: ChooseZone::Hand(PlayerRel::You)",
            "min: 0, max: Amount::Fixed(1)",
            "Effect::ModifyEvent { modifier: Modifier::AddKeyword(KeywordSet::HASTE), duration: Duration::Indefinitely }",
            "step: DelayedStep::EndStep, whose: None",
            "remember: TriggerRemember::EventObject, effects: &[Effect::PutOnBottomOfLibrary { target: TargetSpec::EventObject }]",
        ],
    );
    // What nobody remembers cannot be spoken of.
    refused(&from_hand("ChangeNum$ 1", &format!("{QUICK}\n{UNDER}")));
    // Two cards are not "that creature".
    refused(&from_hand(
        "ChangeNum$ 2 | RememberChanged$ True",
        &format!("{QUICK}\n{UNDER}"),
    ));
    // Nothing may be left over that was not read.
    refused(&from_hand(
        "ChangeNum$ 1 | RememberChanged$ True",
        &format!("{QUICK}\n{UNDER} | SomethingElse$ True"),
    ));
}

/// "When you do": only once the card has gone there.
#[test]
fn when_you_do_asks_whether_it_was_done() {
    let when = |step: &str| {
        from_hand(
            "ChangeNum$ 1 | RememberChanged$ True",
            &format!(
                "{QUICK}\n{UNDER} | RememberChanged$ True | SubAbility$ When\n\
                 SVar:When:DB$ ImmediateTrigger | Execute$ Learn | {step} | SubAbility$ Forget\n\
                 SVar:Learn:DB$ Draw | Defined$ You | NumCards$ 1"
            ),
        )
    };
    says(
        &when("ConditionDefined$ Remembered | ConditionPresent$ Card"),
        &[
            "Effect::CaptureAffected { first: &[Effect::PutOnBottomOfLibrary { target: TargetSpec::EventObject }], then: &[Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::RememberedCount, 1), then: &[Effect::ReflexiveTrigger",
            "Effect::draw(1)",
        ],
    );
    refused(&when(
        "ConditionDefined$ Remembered | ConditionPresent$ Creature",
    ));
}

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

/// "Copy it X times": a counted number of copies of the one card.
#[test]
fn copies_are_counted() {
    says(
        &sorcery(&format!(
            "A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Instant.YouOwn | RememberChanged$ True | SubAbility$ Again\n\
             SVar:Again:DB$ Play | Valid$ Card.IsRemembered | ValidSA$ Spell | ValidZone$ Exile | Amount$ X | AllowRepeats$ True | WithoutManaCost$ True | Optional$ True | CopyCard$ True | SubAbility$ Forget\n\
             SVar:X:Count$Valid Creature.YouCtrl\n\
             {FORGETS}"
        )),
        &[
            "source: PlaySource::Remembered, filter: &Filter::Any, controller: PlayerRel::You, count: PlayCount::Repeated(&",
        ],
    );
}

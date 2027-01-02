//! What an earlier step of the same ability did
//! ([`super::super::earlier_step`]).

use super::read;

/// The statics and the abilities of a script this reader takes, as one text.
fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/3\n{lines}")
}

fn sorcery(lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:1 U\nTypes:Sorcery\n{lines}")
}

const FORGETS: &str = "SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn each_opponent_sacrifices_their_costliest() {
    let each = |count: &str| {
        sorcery(&format!(
            "A:SP$ RepeatEach | RepeatPlayers$ Opponent | RepeatSubAbility$ Pick | SubAbility$ All\n\
             SVar:Pick:DB$ ChooseCard | Defined$ Player.IsRemembered | Choices$ Artifact.RememberedPlayerCtrl+cmcEQX,Creature.RememberedPlayerCtrl+cmcEQX | ChoiceTitle$ One of yours | Mandatory$ True | RememberChosen$ True\n\
             SVar:X:{count}\n\
             SVar:All:DB$ SacrificeAll | ValidCards$ Card.IsRemembered | SubAbility$ Forget\n{FORGETS}"
        ))
    };
    says(
        &each(
            "Count$Valid Artifact.RememberedPlayerCtrl,Creature.RememberedPlayerCtrl$GreatestCardManaCost",
        ),
        &[
            "Effect::SacrificeFilter { who: PlayerRel::EachOpponent, filter: &Filter::GreatestManaValueOfItsController(&Filter::ARTIFACT_OR_CREATURE) }",
        ],
    );
    // A count of other permanents than the choice is another sentence.
    refused(&each(
        "Count$Valid Creature.RememberedPlayerCtrl$GreatestCardManaCost",
    ));
}

#[test]
fn an_exiled_card_is_playable_while_something_is_so() {
    let kept = |oracle: &str, holds: &str, counts: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Top | TriggerDescription$ Whenever it attacks.\n\
             SVar:Top:DB$ Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | StaticAbilities$ May | RememberObjects$ Remembered | ForgetOnMoved$ Exile | Duration$ Permanent | SubAbility$ Forget\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | {holds} | Affected$ Card.IsRemembered | AffectedZone$ Exile | Description$ {oracle}\n\
             SVar:N:{counts}\n{FORGETS}\nOracle:{oracle}"
        ))
    };
    says(
        &kept(
            "You may play that card if you control a Goblin.",
            "CheckSVar$ N",
            "Count$Valid Goblin.YouCtrl",
        ),
        &[
            "Condition = Condition::ControlCount(",
            "ExilePermission::play(PlayWindow::WhileExiledIf(&WHILE",
        ],
    );
    says(
        &kept(
            "During any turn you attacked with two or more creatures, you may play that card.",
            "CheckSVar$ N | SVarCompare$ GE2",
            "Count$AttackersDeclared",
        ),
        &["Condition = Condition::AttackedWithAtLeast(2);"],
    );
    // What the exiled card is asked about would be the card itself.
    refused(&kept(
        "You may play that card if this creature is attacking.",
        "IsPresent$ Card.Self+attacking",
        "Count$AttackersDeclared",
    ));
    refused(&kept(
        "You may play that card.",
        "CheckSVar$ N",
        "Count$Unheard",
    ));
}

#[test]
fn an_exiled_card_says_itself_that_it_may_be_played() {
    let says_so = |kind: &str| {
        sorcery(&format!(
            "A:SP$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Each\n\
             SVar:Each:DB$ RepeatEach | UseImprinted$ True | RepeatCards$ {kind} | Zone$ Exile | RepeatSubAbility$ Gain | SubAbility$ Forget\n\
             SVar:Gain:DB$ Animate | Defined$ Imprinted | staticAbilities$ May | Duration$ Permanent\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | EffectZone$ Exile | Affected$ Card.Self | AffectedZone$ Exile | IsPresent$ Goblin.YouCtrl\n{FORGETS}\n\
             Oracle:Exile two cards. Artifact cards exiled this way gain \"You may cast this card from exile as long as you control a Goblin.\""
        ))
    };
    says(
        &says_so("Artifact.IsRemembered"),
        &[
            "Effect::GrantRememberedExilePermission { filter: &Filter::ARTIFACT, permission: ExilePermission::cast(PlayWindow::WhileExiledIf(&WHILE",
        ],
    );
    // A card that was not exiled this way has no such ability.
    refused(&says_so("Artifact"));
}

#[test]
fn a_milled_card_is_playable_where_it_lies() {
    let milled = |zones: &str| {
        creature(&format!(
            "A:AB$ Mill | Cost$ T | NumCards$ 1 | RememberMilled$ True | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | StaticAbilities$ May | RememberObjects$ RememberedCard | ExileOnMoved$ Graveyard,Exile | SubAbility$ Forget\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | EffectZone$ Command | Affected$ Card.IsRemembered | AffectedZone$ {zones}\n{FORGETS}\n\
             Oracle:{{T}}: Mill a card. You may play that card this turn."
        ))
    };
    says(
        &milled("Graveyard,Exile"),
        &[
            "Effect::PlayRemembered { filter: &Filter::Any, grant: ZonePlayGrant::exiled().with_lands().from_zones(AltCastZones::Zones(&[ZoneRef::Graveyard, ZoneRef::Exile])), duration: Duration::UntilEndOfTurn, limit: None }",
        ],
    );
    refused(&milled("Graveyard,Hand"));
}

#[test]
fn a_later_step_asks_what_the_earlier_one_moved() {
    let asks = |least: &str| {
        creature(&format!(
            "A:AB$ Mill | Cost$ T | Defined$ Player | NumCards$ 1 | RememberMilled$ True | SubAbility$ Gain\n\
             SVar:Gain:DB$ GainLife | LifeAmount$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Land | ConditionCompare$ {least} | SubAbility$ Allow\n\
             SVar:Allow:DB$ Effect | StaticAbilities$ May | RememberObjects$ RememberedCard | ForgetOnMoved$ Graveyard,Exile | SubAbility$ Forget\n\
             SVar:May:Mode$ Continuous | MayPlay$ True | MayPlayLimit$ 1 | Affected$ Card.nonLand+IsRemembered | AffectedZone$ Graveyard,Exile\n{FORGETS}\n\
             Oracle:{{T}}: Each player mills a card. You may cast a spell from among those cards this turn."
        ))
    };
    let when = "Effect::IfCondition { condition: Condition::RememberedMatches(&Filter::LAND), ";
    says(
        &asks("GE1"),
        &[
            when,
            "then: &[Effect::gain_life(2)], otherwise: &[] }",
            "limit: Some(1)",
        ],
    );
    says(
        &asks("EQ0"),
        &[when, "then: &[], otherwise: &[Effect::gain_life(2)] }"],
    );
    refused(&asks("GE2"));
}

#[test]
fn what_nobody_else_asks_for_needs_no_forgetting() {
    let open = |more: &str| {
        creature(&format!(
            "A:AB$ Dig | Cost$ T | DigNum$ 3 | Reveal$ True | ChangeNum$ 1 | ChangeValid$ Land | RestRandomOrder$ True | RememberChanged$ True | SubAbility$ Draw\n\
             SVar:Draw:DB$ Draw | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0\n{more}"
        ))
    };
    says(
        &open(""),
        &["op: AmountCmp::Equal, right: &Amount::Fixed(0)"],
    );
    refused(&open(
        "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Back\n\
         SVar:Back:DB$ ChangeZone | Defined$ Remembered | Origin$ Hand | Destination$ Battlefield",
    ));
    refused(&open(
        "S:Mode$ Continuous | Affected$ Card.Self | AddPower$ N\nSVar:N:Remembered$Amount",
    ));
}

#[test]
fn remembered_cards_are_cast_on_the_terms_the_card_prints() {
    let cast = |terms: &str| {
        sorcery(&format!(
            "A:SP$ Dig | DigNum$ 4 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Cast\n\
             SVar:Cast:DB$ Play | ValidZone$ Exile | ValidSA$ Spell | {terms} | SubAbility$ Forget\n{FORGETS}\n\
             Oracle:Exile the top four cards of your library."
        ))
    };
    says(
        &cast(
            "Valid$ Card.nonLand+IsRemembered+YouOwn+cmcLE7 | WithTotalCMC$ 7 | WithoutManaCost$ True | Optional$ True | Amount$ All",
        ),
        &[
            "Effect::Play { source: PlaySource::Remembered, filter: &Filter::NONLAND,",
            "count: PlayCount::All, cost: PlayCostMode::WithoutPayingWithinTotal(7), cast_only: true, copy: false, exile_instead_of_graveyard: false, optional: true",
        ],
    );
    refused(&cast(
        "Valid$ Card.nonLand | WithTotalCMC$ 7 | WithoutManaCost$ True | Optional$ True",
    ));
}

/// A creature with an ability that triggers on a spell of yours.
fn caster(valid: &str, lines: &str) -> String {
    creature(&format!(
        "T:Mode$ SpellCast | ValidCard$ {valid} | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ Say\n{lines}"
    ))
}

#[test]
fn the_creature_spell_just_cast_enters_with_more_counters() {
    let enters = |effect: &str, counters: &str, count: &str| {
        caster(
            "Creature",
            &format!(
                "SVar:Say:DB$ Effect | RememberObjects$ TriggeredCard | ExileOnMoved$ Stack | ReplacementEffects$ Enter{effect}\n\
                 SVar:Enter:Event$ Moved | ValidCard$ Card.IsRemembered | Destination$ Battlefield | ReplaceWith$ Put | ReplacementResult$ Updated\n\
                 SVar:Put:DB$ PutCounter | Defined$ ReplacedCard | ETB$ True | {counters}\n\
                 SVar:N:{count}"
            ),
        )
    };
    says(
        &enters(
            "",
            "CounterType$ P1P1 | CounterNum$ N",
            "Remembered$CardManaCost/Minus.3",
        ),
        &[
            "Effect::EventSpellEntersWith { kind: CounterKind::P1P1, amount: Amount::SaturatingSub { base: &Amount::EventManaValue, subtract: 3 } }",
        ],
    );
    says(
        &enters(
            " | SetChosenNumber$ N",
            "CounterType$ P1P1 | CounterNum$ Count$ChosenNumber",
            "Count$Valid Goblin.YouCtrl",
        ),
        &["Effect::EventSpellEntersWith { kind: CounterKind::P1P1, amount: Amount::CountOf"],
    );
    says(
        &enters("", "CounterTypes$ P1P1,Trample | CounterNum$ 1", ""),
        &[
            "CounterKind::P1P1, amount: Amount::Fixed(1)",
            "CounterKind::Trample, amount: Amount::Fixed(1)",
        ],
    );
    refused(&enters(
        "",
        "CounterType$ P1P1 | CounterNum$ N",
        "TriggeredCard$Unheard",
    ));
}

#[test]
fn the_spell_just_cast_is_exiled_as_it_resolves() {
    let exiled = |with: &str, then: &str| {
        caster(
            "Instant",
            &format!(
                "SVar:Say:DB$ Effect | RememberObjects$ TriggeredCard | ExileOnMoved$ Stack | ConditionDefined$ TriggeredCard | ConditionPresent$ Card.inZoneStack | ReplacementEffects$ Leave\n\
                 SVar:Leave:Event$ Moved | ValidCard$ Card.IsRemembered+YouOwn | Origin$ Stack | Destination$ Graveyard | Fizzle$ False | ReplaceWith$ Exile\n\
                 SVar:Exile:DB$ ChangeZone | Defined$ ReplacedCard | Origin$ Stack | Destination$ Exile{with}\n\
                 SVar:Then:{then}\n\
                 SVar:Back:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | Destination$ Hand\n{FORGETS}"
            ),
        )
    };
    let goes_on = " | RememberChanged$ True | SubAbility$ Then";
    for (with, then, said) in [
        (
            " | WithCountersType$ CHARGE",
            "DB$ Nothing",
            "counter: Some((CounterKind::Charge, 1)), then: ExiledSpellThen::Stays",
        ),
        (
            goes_on,
            "DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ Back | RememberObjects$ Remembered",
            "counter: None, then: ExiledSpellThen::ReturnsToHandAtNextEndStep",
        ),
        (
            goes_on,
            "DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ Forget",
            "counter: None, then: ExiledSpellThen::BecomesPlotted",
        ),
    ] {
        says(&exiled(with, then), &[said]);
    }
    let suspended = format!("{goes_on} | WithCountersType$ TIME | WithCountersAmount$ 2");
    says(
        &exiled(
            &suspended,
            "DB$ Pump | Defined$ Remembered | ConditionDefined$ Remembered | ConditionPresent$ Card.withoutSuspend | PumpZone$ Exile | KW$ Suspend | Duration$ Permanent",
        ),
        &["counter: Some((CounterKind::Time, 2)), then: ExiledSpellThen::GainsSuspend"],
    );
    // Something else is done with the card.
    refused(&exiled(goes_on, "DB$ Draw | NumCards$ 1"));
}

/// "… don't untap during that player's next untap step", said of a targeted
/// player's permanents as a rule or of the ones there are now.
#[test]
fn a_players_permanents_stay_tapped() {
    let rule = |affected: &str| {
        sorcery(&format!(
            "A:SP$ Effect | ValidTgts$ Opponent | RememberObjects$ Targeted | Duration$ Permanent | StaticAbilities$ Hold | Triggers$ Over\n\
             SVar:Hold:Mode$ Continuous | AffectedZone$ Battlefield | Affected$ {affected} | AddHiddenKeyword$ This card doesn't untap during your next untap step.\n\
             SVar:Over:Mode$ Phase | Phase$ Untap | ValidPlayer$ Player.IsRemembered | Static$ True | Execute$ Gone\n\
             SVar:Gone:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile"
        ))
    };
    says(
        &rule("Creature.RememberedPlayerCtrl,Land.RememberedPlayerCtrl"),
        &[
            "Effect::DontUntapNextUntapStep { who: PlayerRel::Chosen, filter: &HELD1, hold: UntapHold::AllInThatStep }",
        ],
    );
    refused(&rule("Creature.RememberedPlayerCtrl,Land.YouCtrl"));

    let those = |printed: &str| {
        sorcery(&format!(
            "A:SP$ TapAll | ValidTgts$ Player | ValidCards$ Creature | SubAbility$ Hold\n\
             SVar:Hold:DB$ PumpAll | Defined$ Targeted | ValidCards$ Creature | KW$ HIDDEN This card doesn't untap during your next untap step. | Duration$ Permanent\n\
             Oracle:Tap all creatures target player controls. {printed}"
        ))
    };
    for (printed, hold) in [
        (
            "Those creatures don't untap during that player's next untap step.",
            "ThoseInThatStep",
        ),
        (
            "They don't untap during their controller's next untap step.",
            "ThoseInTheirStep",
        ),
    ] {
        says(
            &those(printed),
            &["Effect::TapAllOf", &format!("hold: UntapHold::{hold}")],
        );
    }
    refused(&those("They stay tapped."));
}

/// Of a card that is a land as well nothing can be cast (CR 305.9).
#[test]
fn a_copy_is_cast_of_what_is_no_land() {
    says(
        &sorcery(&format!(
            "A:SP$ ChangeZone | ValidTgts$ Creature.YouOwn | Origin$ Graveyard | Destination$ Exile | RememberChanged$ True | SubAbility$ Cast\n\
             SVar:Cast:DB$ Play | Valid$ Card.IsRemembered | ValidSA$ Spell | ValidZone$ Exile | CopyCard$ True | WithoutManaCost$ True | Optional$ True | SubAbility$ Forget\n{FORGETS}"
        )),
        &["filter: &Filter::NONLAND", "copy: true"],
    );
}

/// What a resolution remembers is asked by the next one in the script alone,
/// so a line that never forgets reads like one that does, unless another
/// ability asks for it.
#[test]
fn a_memory_nobody_else_asks_for_need_not_be_closed() {
    let mills = |more: &str| {
        creature(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Turn\n\
             SVar:Turn:DB$ Mill | NumCards$ 1 | RememberMilled$ True | SubAbility$ Gain\n\
             SVar:Gain:DB$ GainLife | LifeAmount$ N\n\
             SVar:N:Remembered$CardManaCost\n{more}"
        ))
    };
    says(&mills(""), &["Effect::CaptureAffected"]);
    refused(&mills("A:AB$ GainLife | Cost$ T | LifeAmount$ N"));
}

/// "Return another permanent card" leaves no choice but which one.
#[test]
fn what_is_returned_without_a_may_is_returned() {
    says(
        &sorcery(&format!(
            "A:SP$ Sacrifice | SacValid$ Creature | Defined$ Player | RememberSacrificed$ True | SubAbility$ Back\n\
             SVar:Back:DB$ ChangeZone | ConditionDefined$ Remembered | ConditionPresent$ Card.Permanent+YouCtrl | ConditionCompare$ GE1 | Origin$ Graveyard | Destination$ Hand | Hidden$ True | ChangeType$ Permanent.YouCtrl+!IsRemembered | SubAbility$ Forget\n{FORGETS}\n\
             Oracle:Each player sacrifices a creature. If you sacrificed a creature this way, return another permanent card from your graveyard to your hand."
        )),
        &[
            "Condition::RememberedMatches(",
            "Filter::NotRemembered",
            "optional: false",
        ],
    );
}

//! Instructions of the second effects lane ([`super::super::lane_effects2`]).

use super::{TokenLookup, cats, parse, read, transcode};

/// The abilities of a script this reader takes, as one text.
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

fn sorcery(cost: &str, lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:{cost}\nTypes:Sorcery\n{lines}")
}

#[test]
fn a_limited_total_is_read_beside_the_count() {
    let bury = |keys: &str| {
        sorcery(
            "2 B",
            &format!(
                "A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn | {keys}"
            ),
        )
    };
    says(
        &bury("TargetMin$ 0 | TargetMax$ 4 | MaxTotalTargetCMC$ 5"),
        &[
            "TargetReq::up_to(TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You), 4)",
            ".with_constraint(TargetConstraint::TotalAtMost { of: TargetMeasure::ManaValue, most: &Amount::Fixed(5) })",
        ],
    );
    says(
        &format!(
            "{}\nSVar:N:Count$ValidGraveyard Creature.YouOwn",
            bury("TargetMin$ 0 | TargetMax$ N | MaxTotalTargetPower$ 7")
        ),
        &[
            ", 255).with_constraint(TargetConstraint::TotalAtMost { of: TargetMeasure::Power, most: &Amount::Fixed(7) })",
        ],
    );
    // One target, a required one, and a limit nobody announced.
    refused(&bury("MaxTotalTargetCMC$ 5"));
    refused(&bury("TargetMin$ 2 | TargetMax$ 2 | MaxTotalTargetCMC$ 5"));
    refused(&format!(
        "{}\nSVar:N:Count$CardsInYourHand",
        bury("TargetMin$ 0 | TargetMax$ 4 | MaxTotalTargetCMC$ N")
    ));
}

#[test]
fn a_limit_of_x_is_the_x_that_was_announced() {
    let line = |cost: &str| {
        format!(
            "Name:Ledger Beast\nManaCost:{cost}\nTypes:Creature Beast\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Break\nSVar:Break:DB$ Destroy | ValidTgts$ Artifact | TargetMin$ 0 | TargetMax$ 3 | MaxTotalTargetCMC$ X\nSVar:X:Count$xPaid"
        )
    };
    says(&line("X G"), &["most: &Amount::X }"]);
    refused(&line("2 G"));
}

const SEASON: &str =
    "A:SP$ Charm | Choices$ Rest,Strike | CharmNum$ 5 | MinCharmNum$ 0 | CanRepeatModes$ True";

/// "Choose up to five {P} worth of modes": each mode says what it is worth.
#[test]
fn modes_are_counted_by_their_pawprints() {
    let season = |total: &str, rest: &str, strike: &str| {
        sorcery(
            "2 B",
            &format!(
                "{SEASON}{total}\nSVar:Rest:DB$ GainLife | {rest}LifeAmount$ 2 | SpellDescription$ You gain 2 life.\nSVar:Strike:DB$ Destroy | {strike}ValidTgts$ Creature | SpellDescription$ Destroy target creature."
            ),
        )
    };
    let read = season(" | Pawprint$ 5", "Pawprint$ 1 | ", "Pawprint$ 3 | ");
    says(
        &read,
        &[
            "choose: ModeCount { min: 0, max: 5 }, can_repeat_modes: true",
            "mode!(&[Effect::gain_life(2)], pawprints = 1)",
            "targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))), pawprints = 3)",
        ],
    );
    // A mode worth nothing, one worth too much, pawprints nobody counts, and
    // a number of them that is not the number of the charm.
    refused(&season(" | Pawprint$ 5", "Pawprint$ 1 | ", ""));
    refused(&season(
        " | Pawprint$ 5",
        "Pawprint$ 1 | ",
        "Pawprint$ 6 | ",
    ));
    refused(&season("", "Pawprint$ 1 | ", "Pawprint$ 3 | "));
    refused(&season(
        " | Pawprint$ 4",
        "Pawprint$ 1 | ",
        "Pawprint$ 3 | ",
    ));
}

/// "Choose one at random", in a trigger and in the chapters of a Saga, and
/// "if [condition], you choose one instead".
#[test]
fn a_mode_at_random_is_read_with_what_lets_its_player_choose() {
    const MODES: &str = "SVar:Rest:DB$ GainLife | LifeAmount$ 2 | SpellDescription$ You gain 2 life.\nSVar:Think:DB$ Draw | SpellDescription$ Draw a card.";
    let beast = |random: &str| {
        format!(
            "Name:Ledger Beast\nManaCost:2 G\nTypes:Creature Beast\nPT:2/2\nT:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Roll | TriggerDescription$ Whenever this attacks, choose.\nSVar:Roll:DB$ Charm | Choices$ Rest,Think | {random}\n{MODES}\nSVar:N:PlayerCountPropertyYou$CardsDiscardedThisTurn"
        )
    };
    says(
        &beast("Random$ True"),
        &["restriction = ModalRestriction::AtRandomUnless(None))"],
    );
    says(
        &beast("Random$ Compare | RandomCompareSVar$ N | RandomCompare$ LT1"),
        &[
            "restriction = ModalRestriction::AtRandomUnless(Some(&Condition::",
            "Amount::CardsDiscardedThisTurn(PlayerRel::You)",
            "AmountCmp::AtLeast",
        ],
    );
    refused(&beast(
        "Random$ Compare | RandomCompareSVar$ N | RandomCompare$ EQ1",
    ));
    refused(&beast("Random$ Maybe"));
    refused(&beast("Random$ True | ChoiceRestriction$ ThisTurn"));
    let saga = |charm: &str| {
        format!(
            "Name:Ledger Tale\nManaCost:2 G\nTypes:Enchantment Saga\nK:Chapter:2:Roll,Roll\nSVar:Roll:DB$ Charm | Choices$ Rest,Think{charm}\n{MODES}"
        )
    };
    says(
        &saga(" | Random$ True"),
        &["modal_triggered!(Trigger::Chapter(&[1, 2]), &["],
    );
    refused(&saga(" | CharmNum$ 2"));
}

/// "When this enters, [first]", with what the script's lines go on to say.
fn arrival(types: &str, first: &str, rest: &str) -> String {
    format!(
        "Name:Ledger Relic\nManaCost:3\nTypes:{types}\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Begin\nSVar:Begin:DB$ {first}\n{rest}\nSVar:Tidy:DB$ Cleanup | ClearRemembered$ True"
    )
}

/// What a script about Armies and Equipment says, or nothing if it is refused.
fn outfitted(script: &str) -> Option<String> {
    let mut cats = cats();
    for kind in ["Orc", "Army"] {
        cats.creature.push(kind.to_string());
    }
    cats.artifact.push("Equipment".to_string());
    cats.normalize();
    let armies = TokenLookup::held(&[
        (
            "b_0_0_goblin_army",
            "Name:Goblin Army Token\nColors:black\nTypes:Creature Goblin Army\nPT:0/0",
        ),
        (
            "b_0_0_orc_army",
            "Name:Orc Army Token\nColors:black\nTypes:Creature Orc Army\nPT:0/0",
        ),
    ]);
    transcode(&parse(script), &cats, Some(&armies)).map(|body| body.abilities.join("\n"))
}

/// "Amass Goblins 1, then attach this to the amassed Army", "amass Orcs 2.
/// When you do, …": what follows is about the Army that was chosen.
#[test]
fn the_amassed_army_is_what_the_rest_of_the_line_is_about() {
    let worn = outfitted(&arrival(
        "Artifact Equipment",
        "Amass | Type$ Goblin | Num$ 1 | RememberAmass$ True | SubAbility$ Wear",
        "SVar:Wear:DB$ Attach | Defined$ Remembered | SubAbility$ Tidy",
    ))
    .expect("the Army wears it");
    for needle in [
        "Effect::CaptureAffected { first: &[Effect::Amass",
        "then: &[Effect::ForEachRemembered {",
    ] {
        assert!(worn.contains(needle), "no `{needle}` in\n{worn}");
    }
    let struck = |present: &str| {
        arrival(
            "Artifact",
            "Amass | Type$ Orc | Num$ 2 | RememberAmass$ True | SubAbility$ Then",
            &format!(
                "SVar:Then:DB$ ImmediateTrigger | ConditionDefined$ Remembered | ConditionPresent$ {present} | RememberObjects$ Remembered | Execute$ Hit | SubAbility$ Tidy\nSVar:Hit:DB$ DealDamage | ValidTgts$ Creature.OppCtrl | NumDmg$ N\nSVar:N:TriggerRemembered$CardPower"
            ),
        )
    };
    let hit = outfitted(&struck("Card")).expect("the Army strikes");
    for needle in [
        "Effect::ForEachRemembered { filter: &Filter::Any, effects: &[Effect::ReflexiveTrigger { when: ReflexiveWhen::Always, once: true",
        "remember: TriggerRemember::EventObject",
    ] {
        assert!(hit.contains(needle), "no `{needle}` in\n{hit}");
    }
    // A trigger that asks what the Army is, which this one does not.
    assert!(outfitted(&struck("Creature.powerGE3")).is_none());

    let sweep = |present: &str| {
        arrival(
            "Artifact",
            "Amass | Type$ Orc | Num$ 2 | RememberAmass$ True | SubAbility$ Then",
            &format!(
                "SVar:Then:DB$ DamageAll | ValidCards$ Creature.nonGoblin | ValidDescription$ each other one | NumDmg$ N | ConditionDefined$ Remembered | ConditionPresent$ {present} | ConditionCompare$ EQ1 | DamageSource$ Remembered | SubAbility$ Tidy\nSVar:N:Remembered$CardPower"
            ),
        )
    };
    let swept = outfitted(&sweep("Creature")).expect("the Army sweeps");
    assert!(
        swept.contains("then: &[Effect::ForEachRemembered { filter: &Filter::Any, effects: &[Effect::EventObjectDealsDamageEach { amount: Amount::EventPower, filter: &HIT"),
        "{swept}"
    );
    assert!(outfitted(&sweep("Creature.powerGE3")).is_none());
}

/// "Attach it to target creature you control. When you do, …": nothing
/// triggers for an Equipment that was there already (CR 701.3b).
#[test]
fn when_you_do_after_attaching_asks_what_became_attached() {
    let says = |script: &str, needles: &[&str]| {
        let read = outfitted(script).unwrap_or_else(|| panic!("refused:\n{script}"));
        for needle in needles {
            assert!(read.contains(needle), "no `{needle}` in\n{read}");
        }
    };
    says(
        &arrival(
            "Artifact Equipment",
            "Attach | ValidTgts$ Creature.YouCtrl | RememberAttached$ True | SubAbility$ Then",
            "SVar:Then:DB$ ImmediateTrigger | ConditionDefined$ Remembered | ConditionPresent$ Card | RememberObjects$ Targeted | Execute$ Brawl | SubAbility$ Tidy\nSVar:Brawl:DB$ PutCounter | Defined$ DelayTriggerRemembered | CounterType$ P1P1 | CounterNum$ 1",
        ),
        &[
            "Effect::CaptureAffected { first: &[",
            "Effect::IfCondition { condition: Condition::AmountCompare { left: &Amount::RememberedCount, op: AmountCmp::AtLeast, right: &Amount::Fixed(1) }",
            "remember: TriggerRemember::FirstTarget",
        ],
    );
    says(
        &arrival(
            "Creature Dwarf\nPT:2/2",
            "TargetOnly | ValidTgts$ Equipment.YouCtrl | TargetMin$ 0 | TargetMax$ N | SubAbility$ Wear",
            "SVar:Wear:DB$ Attach | Object$ ParentTarget | ValidTgts$ Creature.YouCtrl | RememberAttached$ True | SubAbility$ Then\nSVar:Then:DB$ ImmediateTrigger | ConditionDefined$ Remembered | ConditionPresent$ Card | RememberObjects$ ParentTarget | Execute$ Hit | SubAbility$ Tidy\nSVar:Hit:DB$ DealDamage | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 1 | DamageSource$ DelayTriggerRemembered | NumDmg$ P\nSVar:N:Count$Valid Equipment.YouCtrl\nSVar:P:TriggerRemembered$CardPower",
        ),
        &[
            "Effect::CaptureAffected { first: &[",
            "Effect::WithSecondTarget(&[Effect::ReflexiveTrigger {",
            "Effect::EventObjectDealsDamageEqualToPower { target: TargetSpec::Object(&Filter::CREATURE) }",
        ],
    );
}

/// The abilities of a script that makes tokens, as one text.
fn made(script: &str) -> String {
    super::read_with_tokens(script).abilities.join("\n")
}

const OFFER: &str = "RepeatEach | RepeatPlayers$ Opponent | RepeatOptionalForEachPlayer$ True | RepeatOptionalMessage$ Want one? | RepeatSubAbility$ Theirs | SubAbility$ Yours";

/// "Each opponent may create a token. For each opponent who does, you create
/// one": both ways a script counts who did.
#[test]
fn an_offer_is_asked_first_and_counted_after() {
    let counted = |theirs: &str| {
        arrival(
            "Artifact",
            OFFER,
            &format!(
                "SVar:Theirs:DB$ Token | TokenScript$ r_1_1_goblin | {theirs}SubAbility$ More\nSVar:More:DB$ StoreSVar | SVar$ N | Type$ CountSVar | Expression$ N/Plus.1\nSVar:Yours:DB$ Token | TokenScript$ r_1_1_goblin | TokenAmount$ N | TokenOwner$ You | SubAbility$ Back\nSVar:Back:DB$ StoreSVar | SVar$ N | Type$ Number | Expression$ 0\nSVar:N:Number$0"
            ),
        )
    };
    let asked = "Effect::CaptureAffected { first: &[Effect::AskPlayers { players: PlayerRel::EachOpponent, needs: AskNeeds::Nothing }], then: &[Effect::CreateTokensFor { player: PlayerRel::RememberedPlayer";
    let read = made(&counted("TokenOwner$ Player.IsRemembered | "));
    assert!(read.contains(asked), "{read}");
    assert!(
        read.contains("Amount::Players(PlayerRel::RememberedPlayer)"),
        "{read}"
    );
    let owned = arrival(
        "Artifact",
        OFFER,
        "SVar:Theirs:DB$ Token | TokenScript$ r_1_1_goblin | TokenOwner$ Player.IsRemembered | RememberTokens$ True\nSVar:Yours:DB$ Token | TokenScript$ r_1_1_goblin | TokenAmount$ N | SubAbility$ Tidy\nSVar:N:PlayerCountRememberedOwner$Amount",
    );
    let read = made(&owned);
    assert!(read.contains(asked), "{read}");
    assert!(
        read.contains("Amount::Players(PlayerRel::RememberedPlayer)"),
        "{read}"
    );
    // An offer of which its own player would do the work.
    assert!(super::refused_with_tokens(&counted("")));
}

/// "Each opponent who does can't attack you during their next turn".
#[test]
fn who_accepted_does_not_attack_during_their_next_turn() {
    let truce = |duration: &str| {
        arrival(
            "Artifact",
            OFFER,
            &format!(
                "SVar:Theirs:DB$ Draw | Defined$ Player.IsRemembered\nSVar:Yours:DB$ Effect | EffectOwner$ RememberedOwner.Opponent | RememberObjects$ You | Duration$ {duration} | StaticAbilities$ Truce | SubAbility$ Tidy\nSVar:Truce:Mode$ CantAttack | ValidCard$ Creature.YouCtrl | Target$ Player.IsRemembered"
            ),
        )
    };
    says(
        &truce("UntilTheEndOfYourNextTurn"),
        &[
            "Effect::AskPlayers { players: PlayerRel::EachOpponent, needs: AskNeeds::Nothing }",
            "Effect::CantAttackYouNextTurn { players: PlayerRel::RememberedOpponent }",
        ],
    );
    refused(&truce("UntilYourNextTurn"));
}

/// Tokens that enter tapped under somebody else's control.
#[test]
fn a_tapped_token_for_another_player_enters_tapped() {
    let gift = |owner: &str| {
        arrival(
            "Artifact",
            &format!("Token | {owner}TokenTapped$ True | TokenScript$ r_1_1_goblin"),
            "",
        )
    };
    let read = made(&gift("ValidTgts$ Opponent | TokenOwner$ Targeted | "));
    assert!(
        read.contains("who: PlayerRel::Chosen, tapped: true, attacking: false"),
        "{read}"
    );
    // Your own go the way they always went.
    let read = made(&gift("TokenOwner$ You | "));
    assert!(!read.contains("CreateTokenSized"), "{read}");
    // No creature: a token without power and toughness is tapped as well.
    let relics = TokenLookup::held(&[(
        "c_a_relic",
        "Name:Relic Token\nColors:colorless\nTypes:Artifact",
    )]);
    let script =
        gift("ValidTgts$ Opponent | TokenOwner$ Targeted | ").replace("r_1_1_goblin", "c_a_relic");
    let read = transcode(&parse(&script), &cats(), Some(&relics))
        .expect("a tapped relic")
        .abilities
        .join("\n");
    assert!(
        read.contains("power: Amount::Fixed(0), toughness: Amount::Fixed(0), who: PlayerRel::Chosen, tapped: true"),
        "{read}"
    );
}

/// "If it's the first time that creature has become tapped this turn", of a
/// permanent and as an ability creatures have.
#[test]
fn the_first_tap_of_a_turn_is_its_own_trigger() {
    let watcher = |first: &str| {
        format!(
            "Name:Ledger Watch\nManaCost:2 G\nTypes:Enchantment\nT:Mode$ Taps | ValidCard$ Creature.YouCtrl | {first}PlayerTurn$ True | TriggerZones$ Battlefield | Execute$ Wake\nSVar:Wake:DB$ Untap | Defined$ TriggeredCardLKICopy"
        )
    };
    says(
        &watcher("FirstTime$ True | "),
        &["Trigger::BecomesTappedFirstTimeEachTurn(&Filter::YOUR_CREATURE)"],
    );
    says(
        &watcher(""),
        &["Trigger::BecomesTapped(&Filter::YOUR_CREATURE)"],
    );
    refused(&watcher("FirstTime$ Maybe | "));
    says(
        "Name:Ledger Drill\nManaCost:2 G\nTypes:Enchantment\nS:Mode$ Continuous | Affected$ Creature.YouCtrl | AddTrigger$ Drill\nSVar:Drill:Mode$ Taps | ValidCard$ Card.Self | FirstTime$ True | PlayerTurn$ True | Execute$ Grow\nSVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
        &["Trigger::BecomesTappedFirstTimeEachTurn(&Filter::This)"],
    );
}

/// "Faces a villainous choice — A, or B": the printed words of both, the
/// player who is dealt damage and every opponent one after another.
#[test]
fn a_villainous_choice_is_read_with_its_printed_words() {
    const PRINTED: &str = "Whenever this deals combat damage to a player, that player faces a villainous choice \u{2014} They sacrifice a creature, or they lose 2 life and you draw a card.";
    let raider = |who: &str, printed: &str| {
        format!(
            "Name:Ledger Raider\nManaCost:2 B\nTypes:Creature Pirate\nPT:2/2\nT:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | Execute$ Face\nSVar:Face:DB$ VillainousChoice | Defined$ {who} | Choices$ Give,Bleed\nSVar:Give:DB$ Sacrifice | SacValid$ Creature | Defined$ Remembered\nSVar:Bleed:DB$ LoseLife | LifeAmount$ 2 | Defined$ Player.IsRemembered | SubAbility$ Gain\nSVar:Gain:DB$ Draw | NumCards$ 1\nOracle:{printed}"
        )
    };
    says(
        &raider("TriggeredTarget", PRINTED),
        &[
            "MultiPlayerChoice { players: PlayerRel::DamagedPlayer, labels: &[\"They sacrifice a creature\", \"They lose 2 life and you draw a card\"]",
            "target: PlayerRel::EventPlayer }, Effect::",
            "aggregate: MultiPlayerChoiceAggregate::PerModeChooser",
        ],
    );
    says(
        &raider("Opponent", PRINTED),
        &[
            "Effect::ForEachPlayer { players: PlayerRel::Opponent, effects: &[Effect::PlayersChooseMode(MultiPlayerChoice { players: PlayerRel::EventPlayer,",
        ],
    );
    // Without the words there is nothing to ask with.
    refused(&raider("TriggeredTarget", "A blade in the dark."));
    refused(&raider(
        "TriggeredTarget",
        &format!("{PRINTED}\\n{PRINTED}"),
    ));
}

/// "Target opponent may have you A. If they don't, B."
#[test]
fn a_choice_of_the_target_is_theirs_and_not_its_controllers() {
    let gift = |who: &str| {
        format!(
            "Name:Ledger Gift\nManaCost:2 G\nTypes:Creature Elf\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ask\nSVar:Ask:DB$ GenericChoice | {who} | Choices$ Yes,No\nSVar:Yes:DB$ Draw | NumCards$ 2\nSVar:No:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 2\nOracle:When this creature enters, target opponent may have you draw two cards. If they don't, put two +1/+1 counters on this creature. (They choose.)"
        )
    };
    says(
        &gift("ValidTgts$ Opponent"),
        &[
            "MultiPlayerChoice { players: PlayerRel::Chosen, labels: &[\"Have you draw two cards\", \"Put two +1/+1 counters on this creature\"]",
            "TargetSpec::AnyOpponent",
        ],
    );
}

/// "It enters with counters of one sort if it's this and of another if it's
/// that": one step for each kind of card, of which the first that fits puts
/// the chosen card in.
#[test]
fn a_card_from_the_hand_enters_with_the_counters_of_its_kind() {
    let gate = |steps: &str| {
        format!(
            "Name:Ledger Gate\nManaCost:2\nTypes:Artifact\nA:AB$ ChooseCard | Cost$ T | ChoiceZone$ Hand | Choices$ Creature.YouOwn,Artifact.YouOwn | Optional$ True | SubAbility$ First\n{steps}\nSVar:Tidy:DB$ Cleanup | ClearChosenCard$ True"
        )
    };
    let put = |rest: &str| {
        format!(
            "DB$ ChangeZone | Origin$ Hand | Destination$ Battlefield | Defined$ ChosenCard | ConditionDefined$ ChosenCard | {rest}"
        )
    };
    let two = format!(
        "SVar:First:{}\nSVar:Second:{}",
        put(
            "ConditionPresent$ Creature.nonArtifact | WithCountersType$ P1P1 | WithCountersAmount$ 2 | SubAbility$ Second"
        ),
        put(
            "ConditionPresent$ Artifact.Creature | WithCountersType$ P1P1,CHARGE | WithCountersAmount$ 2 | SubAbility$ Tidy"
        ),
    );
    says(
        &gate(&two),
        &[
            "zone: ChooseZone::Hand(PlayerRel::You), filter: &CHOOSE1, min: 0, max: Amount::Fixed(1), movement: ChooseMove::None, then: &[Effect::IfEventObjectMatches {",
            "Filter::And(&[Filter::InZone(ZoneRef::Hand), Filter::And(&[Filter::ARTIFACT, Filter::CREATURE])])",
            "counters: Some((CounterKind::P1P1, Amount::Fixed(2)))",
            "Effect::AddCounterFilter { filter: &Filter::Reference, kind: CounterKind::Charge, amount: Amount::Fixed(2) }] }",
        ],
    );
    let either = format!(
        "SVar:First:{}\nSVar:Second:{}",
        put(
            "ConditionPresent$ Card.hasXCost | WithCountersType$ P1P1 | WithCountersAmount$ 3 | SubAbility$ Second"
        ),
        put("ConditionPresent$ Card.hasXCost | ConditionCompare$ EQ0 | SubAbility$ Tidy"),
    );
    says(
        &gate(&either),
        &[
            "Filter::And(&[Filter::InZone(ZoneRef::Hand), Filter::Not(&Filter::XInManaCost)])",
            "counters: None",
        ],
    );
    // A card of an opponent's, and a step that says more than its kind.
    refused(&gate(&two).replace("Artifact.YouOwn", "Artifact.OppOwn"));
    refused(&gate(&two.replace(
        "ConditionPresent$ Artifact.Creature",
        "Attacking$ True | ConditionPresent$ Artifact.Creature",
    )));
}

/// "For each opponent who didn't discard two nonland cards this way, you draw
/// a card": the script's own count of them is a loop over the players.
#[test]
fn a_card_is_drawn_for_each_player_who_fell_short() {
    let extort = |compare: &str, valid: &str| {
        sorcery(
            "2 B",
            &format!(
                "A:SP$ Discard | Defined$ Opponent | NumCards$ 2 | Mode$ TgtChoose | RememberDiscarded$ True | SubAbility$ Zero\nSVar:Zero:DB$ StoreSVar | SVar$ N | Type$ Number | Expression$ 0 | SubAbility$ Each\nSVar:Each:DB$ RepeatEach | RepeatPlayers$ Opponent | RepeatSubAbility$ Plus | SubAbility$ Take\nSVar:Plus:DB$ StoreSVar | SVar$ N | Type$ CountSVar | Expression$ N/Plus.1 | ConditionCheckSVar$ Of | ConditionSVarCompare$ {compare}\nSVar:Take:DB$ Draw | NumCards$ N | SubAbility$ Tidy\nSVar:Tidy:DB$ Cleanup | ClearRemembered$ True\nSVar:Of:Remembered$Valid Card.nonLand{valid}"
            ),
        )
    };
    says(
        &extort("LT2", "+RememberedPlayerOwn"),
        &[
            "Effect::ForEachPlayer { players: PlayerRel::Opponent, effects: &[Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::ThisWayBy { what: ThisWay::DiscardedMatching(&",
            "who: PlayerRel::EventPlayer }, 2), then: &[], otherwise: &[Effect::draw(1)] }] }",
        ],
    );
    refused(&extort("GE2", "+RememberedPlayerOwn"));
    refused(&extort("LT2", ""));
}

/// "Gain control of target permanent an opponent controls. That opponent
/// draws three cards": the opponent is who had it before.
#[test]
fn what_follows_a_theft_is_about_who_had_it() {
    let deal = |remember: &str| {
        sorcery(
            "3 U",
            &format!(
                "A:SP$ TargetOnly | ValidTgts$ Permanent.nonLand+OppCtrl | RememberObjects$ {remember} | SubAbility$ Take\nSVar:Take:DB$ GainControl | Defined$ Targeted | NewController$ You | SubAbility$ Give\nSVar:Give:DB$ Draw | Defined$ Remembered | NumCards$ 3 | SubAbility$ Tidy\nSVar:Tidy:DB$ Cleanup | ClearRemembered$ True"
            ),
        )
    };
    says(
        &deal("TargetedController"),
        &[
            "Effect::ForEachPlayer { players: PlayerRel::ControllerOfTarget, effects: &[",
            "who: PlayerRel::EventPlayer",
        ],
    );
    refused(&deal("TargetedOwner"));
}

/// "With {X} in its mana cost" is read off the printed cost, of a spell as of
/// a card, and its opposite is the same filter turned round.
#[test]
fn an_x_in_a_mana_cost_is_a_filter() {
    let watcher = |valid: &str| {
        format!(
            "Name:Ledger Hydra\nManaCost:2 G\nTypes:Creature Hydra\nPT:2/2\nT:Mode$ SpellCast | ValidCard$ {valid} | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ Rest | TriggerDescription$ Whenever you cast a spell with X, gain 2 life.\nSVar:Rest:DB$ GainLife | LifeAmount$ 2"
        )
    };
    says(&watcher("Card.hasXCost"), &["Filter::XInManaCost"]);
    says(
        &watcher("Creature.!hasXCost"),
        &["Filter::Not(&Filter::XInManaCost)"],
    );
    refused(&watcher("Card.hasYCost"));
}

/// The script names the planeswalker, the print its loyalty ability.
#[test]
fn a_loyalty_ability_is_told_from_the_others() {
    let counter = |what: &str| {
        format!(
            "Name:Ledger Denial\nManaCost:1 G\nTypes:Instant\nA:SP$ Counter | TargetType$ Activated | TgtPrompt$ Select target | ValidTgts$ Planeswalker | SpellDescription$ Counter target {what}.\nOracle:Counter target {what}."
        )
    };
    says(
        &counter("loyalty ability of a planeswalker"),
        &[
            "Filter::And(&[Filter::LoyaltyAbility, Filter::ActivatedAbilityFrom(&Filter::PLANESWALKER)])",
        ],
    );
    says(
        &counter("activated ability from a planeswalker source"),
        &["= Filter::ActivatedAbilityFrom(&Filter::PLANESWALKER)"],
    );
}

/// "Choose one. If this spell was cast using teamwork, choose both instead."
/// with two target clauses, one of them about two creatures.
#[test]
fn both_modes_for_a_teamwork_cost() {
    let charm = |text: &str| {
        format!(
            "Name:Ledger Rage\nManaCost:1 R\nTypes:Instant\nK:Teamwork:4\nA:SP$ Charm | CharmNum$ X | Choices$ Wreck,Bash | AdditionalDescription$ . {text}\nSVar:Wreck:DB$ Destroy | ValidTgts$ Artifact.nonCreature | SpellDescription$ Destroy one.\nSVar:Bash:DB$ Pump | ValidTgts$ Creature | NumAtt$ -2 | NumDef$ -2 | IsCurse$ True | SpellDescription$ Shrink one.\nSVar:X:Count$Teamwork.2.1"
        )
    };
    says(
        &charm("If this spell was cast using teamwork, choose both instead."),
        &[
            "AbilityDef::ModalSpell { choose: ModeCount::ONE, modes: &[mode!(&[Effect::destroy(",
            "mode!(&[Effect::PumpTarget {",
        ],
    );
    let body = read(&charm(
        "If this spell was cast using teamwork, choose both instead.",
    ));
    assert_eq!(body.entwine.as_deref(), Some("Some(cost!(Teamwork(4)))"));
}

/// "Harness this" and the ability a harnessed permanent has, which is no
/// clause that is asked again as it resolves.
#[test]
fn a_harnessed_permanent_has_its_infinity_ability() {
    says(
        "Name:Ledger Stone\nManaCost:1 W\nTypes:Legendary Artifact\nA:AB$ AlterAttribute | Cost$ 5 W T | Defined$ Self | Attributes$ Harnessed\nT:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | IsPresent$ Card.Self+harnessed | NoResolvingCheck$ True | TriggerZones$ Battlefield | Execute$ Rest | TriggerDescription$ At the beginning of your end step, gain 2 life.\nSVar:Rest:DB$ GainLife | LifeAmount$ 2",
        &[
            "&[Effect::HarnessSource]",
            "condition = Some(Condition::TriggerOnly(&Condition::IsHarnessed))",
        ],
    );
}

/// "Whenever you cast a prepared spell" and "each creature you control
/// becomes prepared": the spell and the permanent are told apart.
#[test]
fn prepared_spells_and_permanents() {
    let reader = |who: &str| {
        format!(
            "Name:Ravenous Reader\nManaCost:3\nTypes:Artifact Creature Construct\nPT:1/4\nT:Mode$ SpellCast | ValidCard$ Card.prepared | {who}Execute$ Gain | TriggerZones$ Battlefield | TriggerDescription$ Whenever you cast a prepared spell, gain 1 life.\nSVar:Gain:DB$ GainLife | LifeAmount$ 1\nA:AB$ AlterAttribute | Cost$ W T | Defined$ Valid Creature.YouCtrl | Attributes$ Prepared"
        )
    };
    says(
        &reader("ValidActivatingPlayer$ You | "),
        &[
            "Filter::And(&[Filter::PreparedSpell, Filter::ControlledByYou])",
            "Trigger::SpellCast(&",
            "Effect::PrepareAll(&",
        ],
    );
    refused(&reader("ValidActivatingPlayer$ Opponent | "));
    refused(&reader(""));
}

/// "Whenever a spell or ability you control causes one or more cards to be
/// exiled from an opponent's library, you may play those cards …"
#[test]
fn cards_an_ability_exiled_from_a_library_may_be_played() {
    let jest = |cards: &str, cause: &str, play: &str| {
        format!(
            "Name:Ledger Jest\nManaCost:1 U B R\nTypes:Creature Wizard\nPT:3/2\nT:Mode$ ChangesZoneAll | TriggerZones$ Battlefield | ValidCards$ {cards} | Origin$ Library | Destination$ Exile | ValidCause$ {cause} | Execute$ Lend | TriggerDescription$ Whenever it happens, play them.\nSVar:Lend:DB$ Effect | RememberObjects$ TriggeredCards | StaticAbilities$ Play | ForgetOnMoved$ Exile | Duration$ UntilTheEndOfYourNextTurn\nSVar:Play:Mode$ Continuous | MayPlay$ True | {play}Affected$ Card.IsRemembered | AffectedZone$ Exile"
        )
    };
    says(
        &jest(
            "Card.OppOwn",
            "SpellAbility.YouCtrl",
            "MayPlayIgnoreType$ True | ",
        ),
        &[
            "Trigger::ExiledFromLibraryBy { by: PlayerRel::You, whose: PlayerRel::EachOpponent }",
            "Effect::GrantFoundExilePermission(ExilePermission::play(PlayWindow::ThroughYourNextTurn).spend_mana_as_any_type())",
        ],
    );
    says(
        &jest("Card.OppOwn", "SpellAbility.YouCtrl", ""),
        &["ExilePermission::play(PlayWindow::ThroughYourNextTurn))"],
    );
    refused(&jest("Card.YouOwn", "SpellAbility.YouCtrl", ""));
    refused(&jest("Card.OppOwn", "SpellAbility.OppCtrl", ""));
}

/// "Target opponent may draw four cards. If they do, look at that player's
/// hand and you may cast a spell from it for free. If they don't, …"
#[test]
fn an_offer_to_draw_and_what_follows_either_answer() {
    let thief = |payer: &str, no: &str| {
        format!(
            "Name:Ledger Thief\nManaCost:4 B\nTypes:Creature Spirit\nPT:4/4\nT:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Ask | TriggerDescription$ At the beginning of your end step, ask.\nSVar:Ask:DB$ RevealHand | ValidTgts$ Opponent | UnlessCost$ Draw<4/{payer}> | UnlessPayer$ {payer} | UnlessSwitched$ True | Look$ True | RememberRevealedPlayer$ True | SubAbility$ Steal\nSVar:Steal:DB$ Play | Valid$ Card.ControlledBy Player.targetedBy | ValidZone$ Hand | ValidSA$ Spell | WithoutManaCost$ True | Optional$ True | ConditionCheckSVar$ X | SubAbility$ Grow\nSVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 2 | ConditionCheckSVar$ X | ConditionSVarCompare$ {no} | SubAbility$ Tidy\nSVar:Tidy:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$RememberedSize"
        )
    };
    says(
        &thief("Player.targetedBy", "EQ0"),
        &[
            "Effect::AskPlayers { players: PlayerRel::Chosen, needs: AskNeeds::Draw(4) }",
            "Effect::DrawCardsFor { amount: Amount::Fixed(4), who: PlayerRel::RememberedPlayer }",
            "Effect::LookAtChosenHand",
            "owner: PlayerRel::Chosen",
            "cast_only: true",
            "otherwise: &[Effect::AddCounterFilter { filter: &Filter::This,",
        ],
    );
    refused(&thief("You", "EQ0"));
    refused(&thief("Player.targetedBy", "GE2"));
}

/// "Target opponent gains control of target nonland permanent you control. If
/// they do, you draw three cards."
#[test]
fn a_draw_if_the_permanent_changed_hands() {
    says(
        &sorcery(
            "3 U",
            "A:SP$ TargetOnly | ValidTgts$ Opponent | SubAbility$ Give\nSVar:Give:DB$ GainControl | ValidTgts$ Permanent.nonLand+YouCtrl | Defined$ Targeted | NewController$ ParentTarget | RememberControlled$ True | SubAbility$ Three\nSVar:Three:DB$ Draw | Defined$ You | NumCards$ 3 | ConditionDefined$ Remembered | ConditionPresent$ Card.OppCtrl | SubAbility$ Tidy\nSVar:Tidy:DB$ Cleanup | ClearRemembered$ True",
        ),
        &[
            "Effect::WithSecondTarget(&[Effect::GainControlEx {",
            "left: &Amount::ThisWay(ThisWay::ControlChanged)",
            "then: &[Effect::draw(3)], otherwise: &[]",
        ],
    );
}

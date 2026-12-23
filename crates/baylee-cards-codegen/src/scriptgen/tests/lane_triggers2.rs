//! Trigger wordings ([`super::super::lane_triggers2`]).
use super::{cats, parse, read, refusal_reason, tokens, transcode};

#[track_caller]
fn said(script: &str) -> String {
    let (parsed, cats, tokens) = (parse(script), cats(), tokens());
    let body = transcode(&parsed, &cats, Some(&tokens)).unwrap_or_else(|| {
        panic!(
            "should be read in full, refused: {:?}",
            refusal_reason(&parsed, &cats, Some(&tokens))
        )
    });
    format!(
        "{}{}\n{}",
        body.statics,
        body.abilities.join("\n"),
        body.alternative_costs.join("\n")
    )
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
    let read = transcode(&parse(script), &cats(), Some(&tokens()));
    assert!(read.is_none(), "read as\n{}", said(script));
}

/// One creature with a rules line and what it names.
fn creature(lines: &str) -> String {
    format!("Name:Bell Ringer\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}")
}

const GAIN: &str = "SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 5";

/// "Whenever a creature attacks [whom]", and what it says of the attack.
fn attacks(whom: &str) -> String {
    creature(&format!(
        "T:Mode$ Attacks | ValidCard$ Creature | Attacked$ {whom} | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN}"
    ))
}

#[test]
fn an_attack_names_what_the_attacked_player_is() {
    for (whom, what) in [
        ("Player", "DefenderIs::Player(PlayerRel::EachPlayer)"),
        (
            "Player.Opponent",
            "DefenderIs::Player(PlayerRel::EachOpponent)",
        ),
        ("Player.isMonarch", "DefenderIs::Monarch"),
        (
            "Player.withMostLife",
            "DefenderIs::Player(PlayerRel::MostLifeOrTied)",
        ),
        (
            "Player.hasMoreLifeThanYou",
            "DefenderIs::PlayerWithMoreLifeThanYou",
        ),
        (
            "Player.controlsLand_GE8",
            "DefenderIs::PlayerControlling(&Filter::LAND, 8)",
        ),
        ("Battle", "DefenderIs::Battle"),
    ] {
        says(
            &attacks(whom),
            &[&format!(
                "Filter::And(&[Filter::CREATURE, Filter::AttackingDefender({what})])"
            )],
        );
    }
    says(
        &attacks("Player.Opponent,Planeswalker.OppCtrl"),
        &[
            "Filter::Or(&[Filter::AttackingDefender(DefenderIs::Player(PlayerRel::EachOpponent)), Filter::AttackingDefender(DefenderIs::PlaneswalkerOf(PlayerRel::EachOpponent))])",
        ],
    );
    refused(&attacks("Player.Chosen"));
    // The monarch among your opponents, with nothing asked again: no card
    // prints it, so it has no reading.
    refused(&attacks("Player.Opponent+isMonarch"));
}

/// "If that player is the monarch" is asked twice (CR 603.4): the script
/// writes the second time on the executed line.
#[test]
fn what_is_asked_again_of_the_attacked_player_is_an_intervening_if() {
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Creature | Attacked$ Player.Opponent+isMonarch | TriggerZones$ Battlefield | Execute$ Gain\nSVar:Gain:DB$ GainLife | ConditionPlayerDefined$ TriggeredDefendingPlayer | ConditionPlayerContains$ Player.isMonarch | Defined$ You | LifeAmount$ 5",
        ),
        &[
            "Filter::AttackingDefender(DefenderIs::Player(PlayerRel::EachOpponent))",
            "condition = Some(Condition::AttackedPlayerIs(DefenderIs::Monarch))",
        ],
    );
    says(
        &creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Attacked$ Player | CheckSVar$ TriggeredDefendingPlayer$LifeTotal | SVarCompare$ GECount$OppGreatestLifeTotal | Execute$ Gain\n{GAIN}"
        )),
        &["condition = Some(Condition::AttackedPlayerIs(DefenderIs::PlayerNoOpponentTops))"],
    );
}

#[test]
fn creatures_attacking_that_player_are_read_only_beside_the_attacker() {
    let pump = "SVar:Rally:DB$ PumpAll | ValidCards$ Creature.StrictlyOther+YouCtrl+attacking TriggeredDefender | NumAtt$ +2";
    says(
        &creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Attacked$ Player | Execute$ Rally\n{pump}"
        )),
        &["Filter::AttackingDefender(DefenderIs::Player(PlayerRel::DefendingPlayer))"],
    );
    refused(&creature(&format!(
        "T:Mode$ Attacks | ValidCard$ Creature.YouCtrl | Attacked$ Player | TriggerZones$ Battlefield | Execute$ Rally\n{pump}"
    )));
}

#[test]
fn a_move_off_the_battlefield_names_where_it_goes() {
    let leaves = |to: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ {to} | ValidCard$ Creature.Other+YouCtrl | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN}"
        ))
    };
    says(
        &leaves("Hand"),
        &["Trigger::LeavesBattlefieldTo { to: &[ZoneRef::Hand], filter:"],
    );
    says(
        &leaves("Ante,Command,Exile,Hand,Library"),
        &["to: &[ZoneRef::Command, ZoneRef::Exile, ZoneRef::Hand, ZoneRef::Library]"],
    );
    // The older readings stay as they were.
    says(&leaves("Any"), &["Trigger::LeavesBattlefield("]);
    says(&leaves("Exile"), &["Trigger::ExiledFromBattlefield("]);
    refused(&leaves("Sideboard"));
}

#[test]
fn a_mode_of_its_own_for_exile_is_the_move_to_exile() {
    let exiled = |more: &str| {
        creature(&format!(
            "T:Mode$ Exiled | Origin$ Battlefield{more} | ValidCard$ Creature.Other | TriggerZones$ Battlefield | Execute$ Gain\nSVar:Gain:DB$ GainLife | LifeAmount$ X\nSVar:X:TriggeredCard$CardPower"
        ))
    };
    says(&exiled(""), &["Trigger::ExiledFromBattlefield("]);
    refused(&exiled(" | WhileKeyword$ Ability.Craft"));
}

#[test]
fn permanents_that_become_tapped_together_are_one_event() {
    says(
        &creature(&format!(
            "T:Mode$ TapAll | ValidCards$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN}"
        )),
        &["Trigger::OneOrMoreBecomeTapped(&Filter::YOUR_CREATURE)"],
    );
}

/// The two lines of "whenever you scry or surveil, … only once each turn"
/// are one ability; lines that differ in anything else stay unread.
#[test]
fn two_events_of_one_limited_ability_are_one_ability() {
    let lines = |second: &str| {
        creature(&format!(
            "T:Mode$ Scry | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Gain | ActivationLimit$ 1\nT:Mode$ Surveil | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ {second} | ActivationLimit$ 1 | Secondary$ True\n{GAIN}\nSVar:More:DB$ GainLife | Defined$ You | LifeAmount$ 6"
        ))
    };
    let body = read(&lines("Gain"));
    assert_eq!(body.abilities.len(), 1, "{:?}", body.abilities);
    says(
        &lines("Gain"),
        &[
            "triggered!(Trigger::AnyOf(&[Trigger::Scried { who: PlayerRel::You }, Trigger::Surveilled { who: PlayerRel::You, first_this_turn: false }]), ",
            "once_per_turn = true",
        ],
    );
    refused(&lines("More"));
}

#[test]
fn a_trigger_that_happens_only_once_says_so() {
    let once = |limit: &str| {
        creature(&format!(
            "T:Mode$ AttackersDeclared | AttackingPlayer$ You | ValidAttackers$ Creature | ValidAttackersAmount$ GE3 | {limit} | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN}"
        ))
    };
    says(
        &once("GameActivationLimit$ 1"),
        &["triggered!(Trigger::OnlyOnce(&Trigger::AttackWithAtLeast(3)), "],
    );
    refused(&once("GameActivationLimit$ 2"));
    refused(&once("GameActivationLimit$ 1 | ActivationLimit$ 1"));
}

#[test]
fn a_card_discarded_by_anybody_is_heard_from_the_hand() {
    says(
        &creature(&format!(
            "T:Mode$ Discarded | ValidCard$ Card.Self | TriggerController$ TriggeredCardController | Execute$ Gain\n{GAIN}"
        )),
        &["triggered!(Trigger::DiscardedThis, "],
    );
    says(
        &creature(&format!(
            "T:Mode$ Discarded | ValidCard$ Card.Self | ValidCause$ SpellAbility.OppCtrl | Execute$ Gain\n{GAIN}"
        )),
        &["triggered!(Trigger::DiscardedThisByOpponent, "],
    );
}

#[test]
fn a_spell_is_counted_among_those_that_match_and_off_its_casters_turn() {
    let cast = |more: &str| {
        creature(&format!(
            "T:Mode$ SpellCast | ValidCard$ Card.nonCreature | {more} | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN}"
        ))
    };
    says(
        &cast("ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ4"),
        &["Filter::NthMatchingSpellThisTurn(4, &"],
    );
    says(
        &cast("ValidActivatingPlayer$ Player.!Active"),
        &["Filter::And(&[Filter::NONCREATURE, Filter::Not(&Filter::ControlledByActivePlayer)])"],
    );
    refused(&cast(
        "ValidActivatingPlayer$ Player.!Active | ActivatorThisTurnCast$ EQ2",
    ));
}

#[test]
fn a_step_asks_whether_the_creature_is_prepared() {
    says(
        &creature(&format!(
            "T:Mode$ Phase | Phase$ Upkeep | CheckSVar$ Count$ValidSelf Card.!IsPrepared | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN}"
        )),
        &["condition = Some(Condition::SourceMatches(&Filter::Not(&Filter::Prepared)))"],
    );
}

#[test]
fn the_most_life_is_asked_only_as_the_attack_happens() {
    says(
        &creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | NoResolvingCheck$ True | CheckDefinedPlayer$ You.withMostLife | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN}"
        )),
        &[
            "Condition::TriggerOnly(&Condition::PlayerIs(PlayerRel::You, DefenderIs::Player(PlayerRel::MostLifeOrTied)))",
        ],
    );
}

/// "If you've scried or surveilled this turn" asks for either; other readers
/// keep what a single count always was.
#[test]
fn what_you_did_this_turn_is_counted_together() {
    let looked = "SVar:X:Count$YouScryThisTurn/Plus.Y\nSVar:Y:Count$YouSurveilThisTurn";
    let both = "Amount::TimesDoneThisTurn(PlayerRel::You, &[TurnDeed::Scry, TurnDeed::Surveil])";
    let gain = "K:Defender\nT:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Gain";
    says(
        &creature(&format!("{gain} | CheckSVar$ X\n{GAIN}\n{looked}")),
        &[&format!(
            "condition = Some(Condition::AmountAtLeast({both}, 1))"
        )],
    );
    says(
        &creature(&format!(
            "T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | Execute$ Gain | CheckSVar$ N | SVarCompare$ GE2\n{GAIN}\nSVar:N:Count$ThisTurnActivated_Activated.Cycling+YouCtrl"
        )),
        &[
            "Condition::AmountAtLeast(Amount::TimesDoneThisTurn(PlayerRel::You, &[TurnDeed::Cycle]), 2)",
        ],
    );
    says(
        &creature(&format!(
            "S:Mode$ CanAttackDefender | ValidCard$ Card.Self | CheckSVar$ X\nK:Defender\n{looked}"
        )),
        &[both],
    );
    says(
        &creature(&format!(
            "A:AB$ GainLife | Cost$ 1 | LifeAmount$ 1 | CheckSVar$ X\n{looked}"
        )),
        &[both],
    );
    says(
        &creature(&format!(
            "T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | Execute$ Gain\n{GAIN} | ConditionCheckSVar$ N\nSVar:N:Count$ThisTurnCast_Card.YouCtrl+wasCastFromGraveyard/Plus.M\nSVar:M:Count$ThisTurnActivated_Activated.YouCtrl+inZoneGraveyard"
        )),
        &["&[TurnDeed::CastFromGraveyard, TurnDeed::ActivateInGraveyard]"],
    );
    // Another count behind the sum is no deed.
    refused(&creature(&format!(
        "{gain} | CheckSVar$ X\n{GAIN}\nSVar:X:Count$YouScryThisTurn/Plus.Y\nSVar:Y:Count$YouSpinThisTurn"
    )));
}

fn instant(lines: &str) -> String {
    format!("Name:Bell Tolls\nManaCost:1 G\nTypes:Instant\n{lines}")
}

/// "If this spell is the first spell you've cast this game", as a price and
/// as it resolves.
#[test]
fn the_first_spell_of_the_game_is_asked_of_the_spell() {
    says(
        &instant(
            "S:Mode$ AlternativeCost | ValidSA$ Spell | ValidCard$ Card.Self | ValidPlayer$ You | Cost$ 0 | EffectZone$ All | CheckSVar$ X | SVarCompare$ EQ0\nSVar:X:Count$YouCastThisGame\nA:SP$ GainLife | LifeAmount$ 1",
        ),
        &["Condition::FirstSpellOfGame"],
    );
    let stored = |compare: &str| {
        instant(&format!(
            "T:Mode$ SpellCast | ValidCard$ Card.Self | Execute$ Store | Static$ True\nSVar:Store:DB$ StoreSVar | SVar$ X | Type$ Calculate | Expression$ Count$YouCastThisGame\nA:SP$ Draw | SubAbility$ More\nSVar:More:DB$ GainLife | LifeAmount$ 2 | ConditionCheckSVar$ X | ConditionSVarCompare$ {compare}"
        ))
    };
    says(&stored("EQ1"), &["condition: Condition::FirstSpellOfGame"]);
    refused(&stored("EQ2"));
}

#[test]
fn an_attack_requirement_names_the_opponent_by_life() {
    let must = |whom: &str, count: &str| {
        creature(&format!(
            "S:Mode$ MustAttack | ValidCreature$ Card.Self | MustAttack$ {whom} | IsPresent$ Creature.YouCtrl+namedBell Tower; the Tall | PresentCompare$ EQ0\nSVar:X:Count${count}"
        ))
    };
    says(
        &must("Opponent.lifeEQX", "OppGreatestLifeTotal"),
        &[
            "Modifier::MustAttackDefender(DefenderIs::PlayerNoOpponentTops)",
            "Bell Tower, the Tall",
        ],
    );
    refused(&must("Opponent.lifeEQX", "OppLeastLifeTotal"));
    refused(&must("Player.lifeEQX", "OppGreatestLifeTotal"));
}

#[test]
fn a_kind_of_permanent_is_closed_to_that_players_creatures() {
    let closed = |target: &str| {
        creature(&format!(
            "T:Mode$ Phase | Phase$ BeginCombat | TriggerZones$ Battlefield | ValidPlayer$ Opponent | Execute$ Close\nSVar:Close:DB$ Effect | StaticAbilities$ Closed | UnlessCost$ 2 | UnlessPayer$ TriggeredPlayer | RememberObjects$ TriggeredPlayer\nSVar:Closed:Mode$ CantAttack | ValidCard$ Creature.ControlledBy Remembered | Target$ {target}"
        ))
    };
    says(
        &closed("Planeswalker.YouCtrl"),
        &[
            "Effect::PlayerMayPayOr { player: PlayerRel::ActivePlayer, mana: Amount::Fixed(2), effect: &Effect::CreateContinuousEffect",
            "Modifier::CantBeAttackedBy(&Filter::ControlledByActivePlayer)",
        ],
    );
    refused(&closed("Planeswalker.OppCtrl"));
}

/// "You may pay {1} and exile a creature card from your graveyard. When you
/// do, …": one price in two parts, not asked for without such a card.
#[test]
fn mana_and_a_card_from_the_graveyard_are_one_price() {
    says(
        &creature(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Pay\nSVar:Pay:AB$ ImmediateTrigger | Cost$ 1 ExileFromGrave<1/Creature> | Execute$ Gain\nSVar:Gain:DB$ GainLife | LifeAmount$ 5",
        ),
        &[
            "Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::CountOf { filter: ",
            "Effect::PlayerMayPayManaThen { player: PlayerRel::You, cost: mana!(\"{1}\")",
            "destination: SearchDest::Exile",
            "Effect::ReflexiveTrigger",
        ],
    );
}

/// "… tapped and attacking that player": who that is depends on the trigger,
/// and a name no trigger of its kind gives is refused.
#[test]
fn a_token_attacks_the_player_the_trigger_names() {
    const TOKEN: &str = "TokenScript$ r_1_1_goblin | TokenTapped$ True";
    let on = |trigger: &str, whom: &str| {
        creature(&format!(
            "T:{trigger} | TriggerZones$ Battlefield | Execute$ Make\nSVar:Make:DB$ Token | {TOKEN} | TokenAttacking$ {whom}"
        ))
    };
    let attacks = "Mode$ Attacks | ValidCard$ Card.Self";
    let group = "Mode$ AttackersDeclaredOneTarget | ValidAttackers$ Creature.YouCtrl | AttackedTarget$ Player";
    says(
        &on(attacks, "TriggeredDefender"),
        &[
            "&[Effect::AttacksWhom { whom: PlayerRel::DefendingPlayer, or_planeswalker: false }, Effect::CreateTokenAttacking",
        ],
    );
    says(
        &on(group, "TriggeredAttackedTarget"),
        &["Effect::AttacksWhom { whom: PlayerRel::EventPlayer, or_planeswalker: false }"],
    );
    refused(&on(attacks, "TriggeredAttackedTarget"));
    refused(&on(group, "TriggeredDefender"));
    refused(&on(attacks, "Remembered"));
    // One token for each opponent, attacking that one.
    let each = |whom: &str| {
        creature(&format!(
            "T:Mode$ AttackersDeclared | AttackingPlayer$ You | TriggerZones$ Battlefield | Execute$ Each\nSVar:Each:DB$ RepeatEach | RepeatPlayers$ Opponent | ChangeZoneTable$ True | RepeatSubAbility$ Make\nSVar:Make:DB$ Token | {TOKEN} | TokenAttacking$ {whom}"
        ))
    };
    says(
        &each("Remembered"),
        &["Effect::AttacksWhom { whom: PlayerRel::EventPlayer, or_planeswalker: false }"],
    );
    says(
        &each("RememberedPlayer & Valid Planeswalker.ControlledBy Remembered"),
        &["Effect::AttacksWhom { whom: PlayerRel::EventPlayer, or_planeswalker: true }"],
    );
    refused(&each("RememberedPlayer & Valid Planeswalker.YouCtrl"));
}

/// "Look at the top five cards. You may put a creature card from among them
/// onto the battlefield tapped and attacking."
#[test]
fn a_card_found_on_top_joins_the_attack() {
    let digs = |rest: &str| {
        creature(&format!(
            "T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Look\nSVar:Look:DB$ Dig | DigNum$ 5 | ChangeNum$ 1 | Optional$ True | ChangeValid$ Creature | {rest} | Tapped$ True | Attacking$ True | RestRandomOrder$ True"
        ))
    };
    says(
        &digs("DestinationZone$ Battlefield"),
        &[
            "picked: PeekPickDest::Battlefield { tapped: true }",
            "if_picked: &[Effect::JoinAttack(DefinedObjects::Spec(TargetSpec::EventObject))]",
        ],
    );
    refused(&digs("DestinationZone$ Hand"));
    // Only the looker sees the rest, unless the card says "reveal".
    let shown = digs("Reveal$ True | DestinationZone$ Battlefield");
    says(&shown, &["reveal_all: true"]);
    says(
        &format!("{shown}\nOracle:Look at the top five cards of your library."),
        &[
            "reveal_all: false, reveal_chosen: true",
            "Effect::JoinAttack(",
        ],
    );
}

/// "Creatures attacking one of your opponents have trample."
#[test]
fn creatures_attacking_one_of_your_opponents_are_named() {
    says(
        &creature(
            "S:Mode$ Continuous | Affected$ Creature.attacking Opponent | AddKeyword$ Trample",
        ),
        &["Filter::AttackingDefender(DefenderIs::Player(PlayerRel::EachOpponent))"],
    );
    let valid = |whom: &str| {
        creature(&format!(
            "S:Mode$ Continuous | Affected$ Creature.attacking Valid {whom} | AddKeyword$ Trample"
        ))
    };
    says(
        &valid("Planeswalker.OppCtrl"),
        &["Filter::AttackingDefender(DefenderIs::PlaneswalkerOf(PlayerRel::EachOpponent))"],
    );
    refused(&valid("Planeswalker.YouCtrl"));
}

/// "Return those cards … If a land enters this way, it enters tapped."
#[test]
fn exiled_lands_come_back_tapped() {
    let surfer = |tapped: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Leave\nSVar:Leave:DB$ ChangeZone | ValidTgts$ Permanent.Other+YouCtrl | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ Later\nSVar:Later:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ Land | RememberObjects$ RememberedLKI | SubAbility$ Forget\nSVar:Land:DB$ Effect | RememberObjects$ DelayTriggerRemembered | ReplacementEffects$ Enters | ForgetOnMoved$ Exile | SubAbility$ Back\nSVar:Enters:Event$ Moved | ValidCard$ {tapped}.IsRemembered | Destination$ Battlefield | ReplaceWith$ Tap | ReplacementResult$ Updated\nSVar:Tap:DB$ Tap | Defined$ ReplacedCard | ETB$ True\nSVar:Back:DB$ ChangeZone | Origin$ Exile | Destination$ Battlefield | Defined$ DelayTriggerRememberedLKI\nSVar:Forget:DB$ Cleanup | ClearRemembered$ True"
        ))
    };
    says(
        &surfer("Land"),
        &[
            "&[Effect::exile(TargetSpec::Object(&",
            "Effect::AtNextEndStepIfStillExiled { effects: &[Effect::ReturnExiledGroupLandsTapped] }",
        ],
    );
    refused(&surfer("Creature"));
}

/// Five lines of the script are one ability, and none of them is read when the
/// card does not say all five.
#[test]
fn what_is_left_to_chance_is_one_ability() {
    let line = |event: &str, rest: &str| {
        format!("T:Mode$ {event} | TriggerZones$ Battlefield | {rest} | Execute$ Gain\n")
    };
    let all = [
        line("DiscardedAll", "ValidPlayer$ You | Random$ True"),
        line(
            "BecomesTargetOnce",
            "ValidCause$ Card.YouCtrl | Random$ True | Secondary$ True",
        ),
        line(
            "FacesDilemma",
            "ValidPlayer$ You | Random$ True | Secondary$ True",
        ),
        line("FlippedCoinOnce", "ValidPlayer$ You | Secondary$ True"),
        line("RolledDieOnce", "ValidPlayer$ You | Secondary$ True"),
    ]
    .concat();
    let says_all = "Oracle:Whenever you discard one or more cards at random, select one or more targets at random, choose one or more modes at random, flip one or more coins, or roll one or more dice, you gain 5 life.";
    let text = said(&creature(&format!("{all}{GAIN}\n{says_all}")));
    let trigger = "triggered!(Trigger::Performs { action: KeywordAction::LeaveToChance, who: PlayerRel::You, filter: &Filter::Any }";
    assert_eq!(text.matches("triggered!(").count(), 1, "{text}");
    assert!(text.contains(trigger), "{text}");
    let first = line("DiscardedAll", "ValidPlayer$ You | Random$ True");
    refused(&creature(&format!(
        "{first}{GAIN}\nOracle:Whenever you discard one or more cards at random, you gain 5 life."
    )));
    refused(&creature(&format!(
        "{}{GAIN}\n{says_all}",
        line("DiscardedAll", "ValidPlayer$ Opponent | Random$ True")
    )));
}

/// Once for all of them: the kind, who puts them and what gets them.
#[test]
fn counters_put_on_several_permanents_are_one_event() {
    let line = |rest: &str| {
        creature(&format!(
            "T:Mode$ CounterAddedAll | Valid$ Goblin.Other+YouCtrl | TriggerZones$ Battlefield | {rest}Execute$ Gain\n{GAIN}"
        ))
    };
    for (rest, trigger) in [
        (
            "CounterType$ P1P1 | ValidSource$ You | ",
            "Trigger::CountersPutTogether { kind: CounterKind::P1P1, by: PlayerRel::You, filter: &TRIGGER1 }",
        ),
        (
            "CounterType$ LOYALTY | ",
            "Trigger::CountersPutTogether { kind: CounterKind::Loyalty, by: PlayerRel::EachPlayer, filter: &TRIGGER1 }",
        ),
    ] {
        let text = said(&line(rest));
        assert!(text.contains(trigger), "{text}");
    }
    refused(&line(""));
    refused(&line("CounterType$ P1P1 | ValidSource$ Opponent | "));
}

/// "When this enters and whenever you gain life" and "whenever you gain or
/// lose life": one limit of one sentence is one ability, not two.
#[test]
fn a_limited_sentence_with_two_events_is_one_ability() {
    let two = |first: &str, second: &str| {
        let line = |event: &str| {
            format!(
                "T:Mode$ {event} | TriggerZones$ Battlefield | Execute$ Gain | ActivationLimit$ 1"
            )
        };
        creature(&format!(
            "{}\n{} | Secondary$ True\n{GAIN}",
            line(first),
            line(second)
        ))
    };
    let enters = "ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self";
    for (first, second, trigger) in [
        (
            enters,
            "LifeGained | ValidPlayer$ You",
            "Trigger::AnyOf(&[Trigger::ETB, Trigger::GainsLife(PlayerRel::You)])",
        ),
        (
            "LifeGained | ValidPlayer$ You",
            "LifeLost | ValidPlayer$ You",
            "Trigger::AnyOf(&[Trigger::GainsLife(PlayerRel::You), Trigger::LosesLife(PlayerRel::You)])",
        ),
    ] {
        let text = said(&two(first, second));
        assert!(text.contains(trigger), "{text}");
        assert_eq!(text.matches("triggered!(").count(), 1, "{text}");
        assert!(text.contains("once_per_turn = true"), "{text}");
    }
    refused(&two(
        "LifeGained | ValidPlayer$ You",
        "ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.YouCtrl",
    ));
}

#[test]
fn permanents_that_cant_phase_in() {
    says(
        &creature("S:Mode$ CantPhaseIn | ValidCard$ Card.phasedOutPermanent"),
        &["static_ability!(Filter::Any, Modifier::CantPhaseIn)"],
    );
    // Whom else it might mean is not said here.
    refused(&creature(
        "S:Mode$ CantPhaseIn | ValidCard$ Creature.YouCtrl",
    ));
}

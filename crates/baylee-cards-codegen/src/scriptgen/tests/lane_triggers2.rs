//! Trigger wordings ([`super::super::lane_triggers2`]).
use super::read;

fn said(script: &str) -> String {
    let body = read(script);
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
    assert!(super::refused(script), "read as\n{}", said(script));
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

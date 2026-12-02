use super::*;

#[test]
fn wave29_top_amounts_and_static_pt() {
    let dmg_opps = read(
        "Name:Alpha Counter\nManaCost:2 R\nTypes:Creature Beast\nPT:3/3\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigAdd\n\
         SVar:TrigAdd:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X\n\
         SVar:X:PlayerCountRegisteredOpponents$HasPropertywasDealtDamageThisTurn",
    );
    assert!(dmg_opps.abilities[0].contains("Amount::OpponentsDealtDamageThisTurn"));

    let domain_active = read(
        "Name:Border Test\nManaCost:3 R\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | TriggerZones$ Battlefield | Execute$ TrigGain\n\
         SVar:TrigGain:DB$ GainLife | Defined$ TriggeredPlayer | LifeAmount$ X\n\
         SVar:X:Count$DomainActivePlayer",
    );
    assert!(domain_active.abilities[0].contains("Amount::Domain(PlayerRel::ActivePlayer)"));

    let poison_pt = read(
        "Name:Poison Scaler\nManaCost:2 G\nTypes:Creature Horror\nPT:2/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ X | AddToughness$ X\n\
         SVar:X:Count$TotalOppPoisonCounters",
    );
    assert!(poison_pt.abilities[0].contains(
        "Amount::PlayerCounters { player: PlayerRel::EachOpponent, kind: CounterKind::Poison }"
    ));

    let hand_remove = read(
        "Name:Hand Trim\nManaCost:3 G\nTypes:Creature Monk\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | ValidTgts$ Opponent | SubAbility$ TrigRem\n\
         SVar:TrigRem:DB$ RemoveCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ Y\n\
         SVar:Y:TargetedPlayer$CardsInHand",
    );
    assert!(hand_remove.abilities[0].contains("RemoveCounterSubject::Source"));
    assert!(hand_remove.abilities[0].contains("Amount::HandSize(PlayerRel::Chosen)"));
}

#[test]
fn wave29_top_counters_and_surveil_default() {
    let clockwork = read(
        "Name:Clockwork Test\nManaCost:4\nTypes:Artifact Creature Construct\nPT:0/4\n\
         A:AB$ PutCounter | Cost$ X T | Defined$ Self | UpTo$ True | MaxFromEffect$ 4 | CounterType$ P1P0 | CounterNum$ X\n\
         SVar:X:Count$xPaid",
    );
    assert!(
        clockwork.abilities[0].contains("Effect::AddCountersUpTo {")
            && clockwork.abilities[0].contains("amount: Amount::X, maximum: 4 }")
    );

    let remove_all_attached = read(
        "Name:Strip Aura\nManaCost:1 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigStrip\n\
         SVar:TrigStrip:DB$ RemoveCounter | Defined$ Enchanted | CounterType$ All | CounterNum$ All",
    );
    assert!(remove_all_attached.abilities.iter().any(|a| a.contains(
        "Effect::RemoveCounters { subject: RemoveCounterSubject::Attached, kind: None, count: RemoveCounterCount::All }"
    )));

    let surveil_default = read(
        "Name:Default Surveil\nManaCost:1 B\nTypes:Creature Rogue\nPT:2/1\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigS\n\
         SVar:TrigS:DB$ Surveil",
    );
    assert!(surveil_default.abilities[0].contains("Effect::surveil(1)"));
}

#[test]
fn wave29_top_conditions_optional_and_corrupted() {
    let fated = read(
        "Name:Turn Scry\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 3 | SubAbility$ DBScry\n\
         SVar:DBScry:DB$ Scry | ScryNum$ 2 | ConditionPlayerTurn$ True",
    );
    assert!(fated.abilities[0].contains("Condition::YourTurn"));
    assert!(fated.abilities[0].contains("Effect::scry(2)"));

    let escaped = read(
        "Name:Titan Test\nManaCost:1 R W\nTypes:Creature Giant\nPT:6/6\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | SacValid$ Self | ConditionNotPresent$ Card.Self+escaped",
    );
    assert!(escaped.abilities[0].contains("Condition::Not(&Condition::Escaped)"));

    let optional_rem = read(
        "Name:Cleanse Shot\nManaCost:G\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ +2 | NumDef$ +2 | SubAbility$ DBRem\n\
         SVar:DBRem:DB$ RemoveCounter | Defined$ Targeted | Optional$ True | CounterType$ M1M1 | CounterNum$ 1",
    );
    assert!(optional_rem.abilities[0].contains("Effect::MayDo"));

    let optional_fight = read(
        "Name:Brawler Test\nManaCost:1 G\nTypes:Creature Insect\nPT:3/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigFight\n\
         SVar:TrigFight:DB$ Fight | Defined$ Self | ValidTgts$ Creature.OppCtrl | Optional$ True",
    );
    assert!(optional_fight.abilities[0].contains("Effect::MayDo"));
    assert!(optional_fight.abilities[0].contains("Effect::Fight"));

    let corrupted_drain = read(
        "Name:Corrupt Pulse\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ LoseLife | Defined$ Opponent.IsCorrupted | LifeAmount$ 3",
    );
    assert!(corrupted_drain.abilities[0].contains("Effect::ForEachPlayer"));
    assert!(corrupted_drain.abilities[0].contains("CounterKind::Poison"));

    let necrotitan = read(
        "Name:Corrupt Sac\nManaCost:2 B B\nTypes:Creature Horror\nPT:6/6\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | SacValid$ Creature | Defined$ You | ConditionCheckSVar$ X | ConditionSVarCompare$ LT3\n\
         SVar:X:PlayerCountOpponents$HighestCounters.Poison",
    );
    assert!(
        necrotitan.abilities[0].contains("Condition::Not(&Condition::OpponentPoisonAtLeast(3))")
    );

    let bolt_check = read(
        "Name:Artifact Bolt\nManaCost:R\nTypes:Instant\n\
         A:SP$ DealDamage | NumDmg$ 2 | ValidTgts$ Creature | ConditionCheckSVar$ C | ConditionSVarCompare$ EQ0 | SubAbility$ D2\n\
         SVar:D2:DB$ DealDamage | Defined$ Targeted | NumDmg$ 4 | ConditionCheckSVar$ C | ConditionSVarCompare$ EQ1\n\
         SVar:C:Targeted$Valid Creature.Artifact",
    );
    assert!(bolt_check.abilities[0].contains("Condition::ObjectMatches"));
}

#[test]
fn wave29_top_pox_tokens_combat_statics_and_dice() {
    let pox = read(
        "Name:Third Wave\nManaCost:B B B\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ DBLose | AILifeThreshold$ 1\n\
         SVar:DBLose:DB$ LoseLife | LifeAmount$ A | Defined$ Player.IsRemembered | SubAbility$ DBDisc\n\
         SVar:DBDisc:DB$ Discard | NumCards$ C | Defined$ Player.IsRemembered | Mode$ TgtChoose | SubAbility$ DBSac\n\
         SVar:DBSac:DB$ Sacrifice | SacValid$ Creature | Amount$ E | Defined$ Player.IsRemembered\n\
         SVar:A:PlayerCountRemembered$LifeTotal/ThirdUp\n\
         SVar:C:PlayerCountRemembered$CardsInHand/ThirdUp\n\
         SVar:E:PlayerCountRemembered$Valid Creature.RememberedPlayerCtrl/ThirdUp",
    );
    assert!(pox.abilities[0].contains("Effect::LoseLife"));
    assert!(pox.abilities[0].contains("Effect::DiscardAmountForPlayers"));
    assert!(pox.abilities[0].contains("Effect::SacrificeAmountForPlayers"));
    assert!(
        pox.abilities[0]
            .contains("Amount::divided(&Amount::LifeTotal(PlayerRel::Recipient), 3, true)")
    );

    let cutter = read_with_tokens(
        "Name:Cutter Test\nManaCost:1 R\nTypes:Artifact Equipment\n\
         T:Mode$ SpellCast | ValidCard$ Card.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigTok | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ2\n\
         SVar:TrigTok:DB$ Token | TokenScript$ r_1_1_goblin | TokenOwner$ You | RememberTokens$ True | SubAbility$ DBAtt\n\
         SVar:DBAtt:DB$ Attach | Defined$ Remembered | Optional$ True | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         K:Equip:1 R",
    );
    let cutter_trig = cutter
        .abilities
        .iter()
        .find(|a| a.contains("Effect::CaptureAffected"))
        .expect("expected CaptureAffected token-attach trigger");
    assert!(cutter_trig.contains("Effect::CaptureAffected { first: &[Effect::CreateToken"));
    assert!(cutter_trig.contains("Effect::ForEachRemembered { filter: &Filter::Any, effects: &[Effect::MayDo { effects: &[Effect::AttachSelf { target: TargetSpec::EventObject }] }] }"));

    let combat_rm = read(
        "Name:Maze Exit\nManaCost:W\nTypes:Enchantment\n\
         A:AB$ RemoveFromCombat | Cost$ 0 | ValidTgts$ Creature.YouCtrl+attacking",
    );
    assert!(combat_rm.abilities[0].contains("Effect::RemoveTargetFromCombat { unblock: false }"));

    let foretell_any = read(
        "Name:Foretell Steed\nManaCost:3 U\nTypes:Creature Horse\nPT:3/3\n\
         S:Mode$ Continuous | Affected$ You | AddKeyword$ Foretell on any player's turn | Secondary$ True",
    );
    assert!(
        foretell_any.abilities[0].contains("Modifier::MayForetellAnyTurn { who: PlayerRel::You }")
    );

    let unblockable_sac = read(
        "Name:Sac Sneak\nManaCost:2 U\nTypes:Creature Merfolk\nPT:3/2\n\
         S:Mode$ CantBlockBy | ValidAttacker$ Card.Self | CheckSVar$ S\n\
         SVar:S:PlayerCountPropertyYou$SacrificedThisTurn Artifact",
    );
    assert!(unblockable_sac.abilities[0].contains("Amount::PermanentsSacrificedThisTurn"));

    let defined_ctrl = read(
        "Name:Damage Pop\nManaCost:1 W W\nTypes:Creature Cleric\nPT:2/2\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | TriggerZones$ Battlefield | Execute$ TrigD\n\
         SVar:TrigD:DB$ Destroy | ValidTgts$ Enchantment | TargetsWithDefinedController$ TriggeredTarget",
    );
    assert!(defined_ctrl.abilities[0].contains("TargetSpec::ObjectOfEventPlayer("));

    let die_scry = read(
        "Name:Die Bounce\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Hand | SubAbility$ DBRoll\n\
         SVar:DBRoll:DB$ RollDice | ResultSVar$ Result | ResultSubAbilities$ 1-3:DBScry\n\
         SVar:DBScry:DB$ Scry | ScryNum$ Result",
    );
    assert!(die_scry.abilities[0].contains("Effect::Scry { amount: Amount::LastDieRoll }"));

    let rand_target = read(
        "Name:Random Target\nManaCost:1 G\nTypes:Instant\n\
         A:SP$ ChooseNumber | Min$ 1 | Max$ 4 | Random$ True | SubAbility$ DBPump\n\
         SVar:DBPump:DB$ Pump | ValidTgts$ Creature | NumAtt$ +X | NumDef$ +X\n\
         SVar:X:Count$ChosenNumber",
    );
    assert!(rand_target.abilities[0].contains("Effect::ChooseNumberAtRandom"));
    assert!(
        rand_target.abilities[0].contains("TargetReq::one(TargetSpec::Object(&Filter::CREATURE))")
    );
}

#[test]
fn wave29_top_soundness_refusal_pins() {
    // 1. Bare RemoveFromCombat without attacking/blocking combat filter stays refused.
    assert!(refused(
        "Name:BadRemoveCombat\nManaCost:W\nTypes:Instant\n\
         A:SP$ RemoveFromCombat | ValidTgts$ Creature"
    ));
    // 2. RemoveFromCombat Defined$ Self alongside a player target stays refused.
    assert!(refused(
        "Name:BadSelfPlayerCombat\nManaCost:R\nTypes:Creature\nPT:1/1\n\
         A:AB$ RemoveFromCombat | Cost$ T | ValidTgts$ Opponent | Defined$ Self"
    ));
    // 3. Multi-player optional/each-player Scry stays refused (ScryFor asks controller, not player).
    assert!(refused(
        "Name:BadEachScry\nManaCost:2\nTypes:Artifact Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigS\n\
         SVar:TrigS:DB$ Scry | ScryNum$ 1 | Defined$ Player | Optional$ True"
    ));
    // 4. Secondary$ False must never be silently dropped.
    assert!(refused(
        "Name:BadSecondaryFalse\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Draw | NumCards$ 1 | Secondary$ False"
    ));
    // 5. TargetsWithDefinedController on Attacks trigger (event_player unbound) stays refused.
    assert!(refused(
        "Name:BadAttackDefCtrl\nManaCost:3 W\nTypes:Creature Soldier\nPT:2/3\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ TrigTap\n\
         SVar:TrigTap:DB$ Tap | ValidTgts$ Creature | TargetsWithDefinedController$ RememberedPlayer"
    ));
    // 6. PutCounterAll targeting a player stays refused (AddCounterFilter cannot read res.chosen_player).
    assert!(refused(
        "Name:BadPutCounterAllPlayer\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ PutCounterAll | ValidTgts$ Player | ValidCards$ Creature | CounterType$ P1P1 | CounterNum$ 1"
    ));
    // 7. DamageDealtOnce + TriggeredSourceController stays refused (event_object unbound).
    assert!(refused(
        "Name:BadSliverLife\nManaCost:3 W\nTypes:Creature Sliver\nPT:3/3\n\
         T:Mode$ DamageDone | ValidSource$ Sliver | TriggerZones$ Battlefield | Execute$ TrigGain\n\
         SVar:TrigGain:DB$ GainLife | Defined$ TriggeredSourceController | LifeAmount$ X\n\
         SVar:X:TriggerCount$DamageAmount"
    ));
    // 8. Multi-player TargetMin$ 0 | TargetMax$ MaxTgt stays refused (TargetPlayerOrController reads first only).
    assert!(refused(
        "Name:BadMultiPlayerGain\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ GainLife | ValidTgts$ Player | TargetMin$ 0 | TargetMax$ MaxTgt | LifeAmount$ 6\n\
         SVar:MaxTgt:PlayerCountPlayers$Amount"
    ));

    // Conflicting `OptionalDecider$` across two triggers sharing `Execute$` on an
    // Escape-sacrifice creature must stay refused so mandatory effects are not
    // silently wrapped in `MayDo`.
    assert!(
        transcode(
            &parse(
                "Name:Bad Titan\nManaCost:1 G U\nTypes:Creature Giant\nPT:6/6\n\
                 T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigSac\n\
                 SVar:TrigSac:DB$ Sacrifice | SacValid$ Self | ConditionNotPresent$ Card.Self+escaped\n\
                 T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigGain\n\
                 T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigGain | OptionalDecider$ You | Secondary$ True\n\
                 SVar:TrigGain:DB$ GainLife | LifeAmount$ 3",
            ),
            &cats(),
            None,
        )
        .is_none(),
        "mismatched OptionalDecider on shared Execute$ must stay refused"
    );
}

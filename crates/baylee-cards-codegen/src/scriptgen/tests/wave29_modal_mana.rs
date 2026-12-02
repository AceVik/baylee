//! Synthetic unit tests and soundness refusal pins for Wave 29 Lane 5
//! (`wave29_modal_mana.rs`).

use super::{read, read_with_tokens, refused};

#[test]
fn wave29_modal_mana_first_noncreature_and_enchanted_player_triggers() {
    let opp_first = read(
        "Name:TaxSentry\nManaCost:W\nTypes:Artifact Creature Soldier\nPT:1/1\n\
         T:Mode$ SpellCast | ValidCard$ Card.nonCreature | ValidActivatingPlayer$ Player.Opponent | \
         ActivatorThisTurnCast$ EQ1 | Execute$ TrigDraw | TriggerZones$ Battlefield\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert_eq!(
        opp_first.abilities,
        [
            "triggered!(Trigger::FirstNoncreatureSpellCast(PlayerRel::EachOpponent), \
             &[Effect::draw(1)])"
        ]
    );

    let your_first = read(
        "Name:QuietScholar\nManaCost:1 U\nTypes:Creature Wizard\nPT:1/2\n\
         T:Mode$ SpellCast | ValidCard$ Card.nonCreature | ValidActivatingPlayer$ You | \
         ActivatorThisTurnCast$ EQ1 | Execute$ TrigDraw | TriggerZones$ Battlefield\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert_eq!(
        your_first.abilities,
        ["triggered!(Trigger::FirstNoncreatureSpellCast(PlayerRel::You), &[Effect::draw(1)])"]
    );

    let curse_cast = read(
        "Name:HushCurse\nManaCost:W\nTypes:Enchantment Aura Curse\nK:Enchant:Player\n\
         T:Mode$ SpellCast | ValidCard$ Card.nonCreature | ValidActivatingPlayer$ Player.EnchantedBy | \
         TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        curse_cast
            .statics
            .contains("Filter::ControlledByEnchantedPlayer")
            && curse_cast
                .abilities
                .iter()
                .any(|a| a.starts_with("triggered!(Trigger::SpellCast(&TRIGGER1),")),
        "{} / {:?}",
        curse_cast.statics,
        curse_cast.abilities
    );

    let curse_draw = read(
        "Name:MindDrainCurse\nManaCost:2 B\nTypes:Enchantment Aura Curse\nK:Enchant:Player\n\
         T:Mode$ Drawn | ValidCard$ Card.OwnedBy Player.EnchantedBy | TriggerZones$ Battlefield | \
         Execute$ TrigLose\n\
         SVar:TrigLose:DB$ LoseLife | Defined$ TriggeredPlayer | LifeAmount$ 1",
    );
    assert!(
        curse_draw
            .abilities
            .iter()
            .any(|a| a.contains("Trigger::Draws(PlayerRel::EnchantedPlayer)")),
        "{:?}",
        curse_draw.abilities
    );

    // Soundness refusal pin: non-Aura enchantment must not read `Player.EnchantedBy`.
    assert!(refused(
        "Name:BadNonAuraCurse\nManaCost:1 U\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Player.EnchantedBy | \
         TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1"
    ));
}

#[test]
fn wave29_modal_mana_self_spell_cast_svar_and_turn_face_up() {
    let with_c = read(
        "Name:VoidCaller\nManaCost:5\nTypes:Creature Eldrazi\nPT:4/4\n\
         T:Mode$ SpellCast | ValidCard$ Card.Self | CheckSVar$ CastSA>Count$Adamant_1.Colorless.1.0 | \
         Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert_eq!(
        with_c.abilities,
        ["triggered!(Trigger::CastThisWithMana(ManaColor::Colorless), &[Effect::draw(1)])"]
    );

    let without_c = read(
        "Name:VoidStalker\nManaCost:3 G\nTypes:Creature Eldrazi\nPT:4/4\n\
         T:Mode$ SpellCast | ValidCard$ Card.Self | CheckSVar$ CastSA>Count$Adamant_1.Colorless.0.1 | \
         Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert_eq!(
        without_c.abilities,
        [
            "triggered!(Trigger::SpellCast(&Filter::This), &[Effect::draw(1)], \
             condition = Some(Condition::AmountCompare { \
             left: &Amount::ManaColorSpentToCast(ManaColor::Colorless), \
             op: AmountCmp::Equal, right: &Amount::Fixed(0) }))"
        ]
    );

    let second_spell = read(
        "Name:SkyAdept\nManaCost:2 W\nTypes:Creature Monk\nPT:2/2\n\
         T:Mode$ SpellCast | ValidCard$ Card.Self | CheckSVar$ X | Execute$ TrigCopy\n\
         SVar:TrigCopy:DB$ CopySpellAbility | Defined$ TriggeredSpellAbility\n\
         SVar:X:Count$ThisTurnCast_Card.YouCtrl+!CastSaSource",
    );
    assert!(
        second_spell.abilities[0].contains("Trigger::SpellCast(&Filter::This)")
            && second_spell.abilities[0].contains(
                "Condition::AmountAtLeast(Amount::SpellsCastThisTurn(PlayerRel::You), 2)"
            ),
        "{:?}",
        second_spell.abilities
    );

    let morph_self_or_creature = read(
        "Name:FlipWatcher\nManaCost:2 G\nTypes:Creature Beast\nPT:2/2\n\
         T:Mode$ TurnFaceUp | ValidCard$ Card.Self,Creature.Other+YouCtrl | \
         TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        morph_self_or_creature
            .statics
            .contains("Filter::Or(&[Filter::This, Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou])])")
            && morph_self_or_creature.abilities[0]
                .contains("Trigger::TurnedFaceUpMatching(&TRIGGER1)"),
        "{} / {:?}",
        morph_self_or_creature.statics,
        morph_self_or_creature.abilities
    );

    let morph_any = read(
        "Name:FlipSeer\nManaCost:2 U\nTypes:Creature Illusion\nPT:1/3\n\
         T:Mode$ TurnFaceUp | ValidCard$ Card.Self,Permanent | TriggerZones$ Battlefield | \
         Execute$ TrigScry\n\
         SVar:TrigScry:DB$ Scry | ScryNum$ 1",
    );
    assert_eq!(
        morph_any.abilities,
        ["triggered!(Trigger::TurnedFaceUpMatching(&Filter::Any), &[Effect::scry(1)])"]
    );
}

#[test]
fn wave29_modal_mana_counter_added_removed_and_damage_no_source() {
    let reach = read(
        "Name:HourChime\nManaCost:2 U\nTypes:Artifact\n\
         T:Mode$ CounterAdded | ValidCard$ Card.Self | TriggerZones$ Battlefield | \
         CounterType$ HOUR | CounterAmount$ EQ12 | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 7",
    );
    assert_eq!(
        reach.abilities,
        ["triggered!(Trigger::CountersReach { kind: counters::HOUR, n: 12 }, &[Effect::draw(7)])"]
    );

    let once_counter = read(
        "Name:ColonyWatcher\nManaCost:2 G\nTypes:Creature Scout\nPT:2/2\n\
         T:Mode$ CounterAdded | ValidCard$ Creature.Other | ValidSource$ You | \
         CounterType$ P1P1 | TriggerZones$ Battlefield | ActivationLimit$ 1 | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert_eq!(
        once_counter.abilities,
        [
            "triggered!(Trigger::CountersPlaced { filter: &Filter::ANOTHER_CREATURE, \
             kind: CounterKind::P1P1, by: PlayerRel::You, first_this_turn: false }, \
             &[Effect::draw(1)], once_per_turn = true)"
        ]
    );

    let suspend_last = read(
        "Name:TimeRider\nManaCost:2 W\nTypes:Creature Knight\nPT:2/2\nK:Suspend:3:1 W\n\
         T:Mode$ CounterRemoved | ValidCard$ Card.Self | TriggerZones$ Exile | \
         CounterType$ TIME | NewCounterAmount$ 0 | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        suspend_last.abilities.iter().any(|a| {
            a == "triggered!(Trigger::LastCounterRemoved { kind: CounterKind::Time, by: None }, \
                  &[Effect::draw(1)], zone = TriggerZone::Exile)"
        }),
        "{:?}",
        suspend_last.abilities
    );

    let damage_no_src = read_with_tokens(
        "Name:HuskSpawner\nManaCost:3 B B\nTypes:Creature Zombie\nPT:4/2\n\
         T:Mode$ DamageDone | ValidTarget$ Creature.Self | Execute$ TrigTok\n\
         SVar:TrigTok:DB$ Token | TokenScript$ r_1_1_goblin | TokenOwner$ You",
    );
    assert!(
        damage_no_src.abilities[0].starts_with(
            "triggered!(Trigger::DealsDamageToObject { source: &Filter::Any, recipient: &Filter::This },"
        ),
        "{:?}",
        damage_no_src.abilities
    );

    // Soundness refusal pins:
    for bad in [
        // Uncapped CounterAdded (per-counter != per-batch).
        "Name:BadBatchCounter\nManaCost:2 G\nTypes:Creature\nPT:1/1\n\
         T:Mode$ CounterAdded | ValidCard$ Card.Self | TriggerZones$ Battlefield | \
         CounterType$ P1P1 | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
        // CounterRemoved in Exile without NewCounterAmount$ 0 (every counter, not last).
        "Name:BadExileRemoved\nManaCost:2 U\nTypes:Creature\nPT:2/2\nK:Suspend:3:1 U\n\
         T:Mode$ CounterRemoved | ValidCard$ Card.Self | TriggerZones$ Exile | \
         CounterType$ TIME | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
        // DamageDone with no ValidSource$ reading TriggeredSourceController (event_player is None).
        "Name:BadDmgSrcCtrl\nManaCost:B B B B\nTypes:Creature Horror\nPT:5/5\n\
         T:Mode$ DamageDone | ValidTarget$ Card.Self | TriggerZones$ Battlefield | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | Amount$ 1 | SacValid$ Permanent | Defined$ TriggeredSourceController",
        // DamageDone with no ValidSource$ and CombatDamage$ True.
        "Name:BadDmgCombat\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ DamageDone | ValidTarget$ Card.Self | CombatDamage$ True | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave29_modal_mana_paired_gy_etb_and_refusals() {
    let paired = read(
        "Name:Gravewarden\nManaCost:1 W B\nTypes:Creature Knight\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Graveyard | Destination$ Battlefield | \
         TriggerZones$ Battlefield | ValidCard$ Creature.YouCtrl+Other,Card.Self | Execute$ TrigPut\n\
         T:Mode$ ChangesZone | Destination$ Battlefield | TriggerZones$ Battlefield | \
         ValidCard$ Creature.YouCtrl+Other+wasCastFromGraveyardByYou,Card.Self+wasCastFromGraveyardByYou | \
         Execute$ TrigPut | Secondary$ True\n\
         SVar:TrigPut:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert_eq!(paired.abilities.len(), 1, "{:?}", paired.abilities);
    assert!(
        paired.abilities[0]
            .starts_with("triggered!(Trigger::EntersBattlefieldFromGraveyardOrCast(&TRIGGER1),"),
        "{:?}",
        paired.abilities
    );

    // Soundness refusal pins:
    for bad in [
        // Unpaired Origin$ Graveyard on non-Self.
        "Name:BadUnpairedGy\nManaCost:1 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Graveyard | Destination$ Battlefield | \
         TriggerZones$ Battlefield | ValidCard$ Creature.YouCtrl+Other | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
        // `wasCastFromYourGraveyardByYou` without `YouOwn` would wrongly fire for opponent's graveyard.
        "Name:BadYourGyNoOwn\nManaCost:G\nTypes:Creature\nPT:1/2\n\
         T:Mode$ ChangesZone | Origin$ Graveyard | Destination$ Battlefield | \
         TriggerZones$ Battlefield | ValidCard$ Card.Self,Creature.YouCtrl | Execute$ TrigDraw\n\
         T:Mode$ ChangesZone | Destination$ Battlefield | TriggerZones$ Battlefield | \
         ValidCard$ Card.Self+wasCastFromYourGraveyardByYou,Creature.YouCtrl+wasCastFromYourGraveyardByYou | \
         Execute$ TrigDraw | Secondary$ True\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn wave29_modal_mana_unless_then_else_and_conditional_counter() {
    let counter_when_paid = read(
        "Name:TaxSurveil\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | UnlessCost$ 2 | \
         UnlessResolveSubs$ WhenPaid | SubAbility$ DBSurveil\n\
         SVar:DBSurveil:DB$ Surveil | Amount$ 2",
    );
    assert_eq!(
        counter_when_paid.abilities,
        [
            "spell!(&[Effect::PlayerMayPayThenElse { player: PlayerRel::ControllerOfTarget, \
             mana: Amount::Fixed(2), paid: &[Effect::surveil(2)], \
             unpaid: &[Effect::CounterTargetSpell] }], \
             targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))))"
        ]
    );

    let repeated_color = read(
        "Name:WindStorm\nManaCost:2 G G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | \
         Execute$ TrigWind\n\
         SVar:TrigWind:DB$ PutCounter | Defined$ Self | CounterType$ WIND | CounterNum$ 1 | \
         SubAbility$ SacSelf\n\
         SVar:SacSelf:DB$ Sacrifice | UnlessCost$ Y | UnlessColor$ G | UnlessPayer$ You | \
         UnlessResolveSubs$ WhenPaid | SubAbility$ DBDmg\n\
         SVar:DBDmg:DB$ DamageAll | NumDmg$ Y | ValidCards$ Creature | ValidPlayers$ Player\n\
         SVar:Y:Count$CardCounters.WIND",
    );
    assert!(
        repeated_color.abilities[0].contains(
            "Effect::PlayerMayPayManaEachThenElse { player: PlayerRel::You, each: mana!(\"{G}\"), \
             times: Amount::CountersOnSource(counters::WIND),"
        ) && repeated_color.abilities[0].contains("unpaid: &[Effect::SacrificeSelf]"),
        "{:?}",
        repeated_color.abilities
    );

    let switched_when_not_paid = read(
        "Name:BriarSlug\nManaCost:1 G G\nTypes:Creature Slug\nPT:2/4\n\
         T:Mode$ Blocks | ValidCard$ Card.Self | Execute$ PumpSelf\n\
         SVar:PumpSelf:DB$ Pump | Defined$ Self | KW$ First Strike | UnlessCost$ 1 G | \
         UnlessPayer$ You | UnlessSwitched$ True | UnlessResolveSubs$ WhenNotPaid | \
         SubAbility$ PumpOpp\n\
         SVar:PumpOpp:DB$ PumpAll | ValidCards$ Creature.blockedBySource | KW$ First Strike",
    );
    assert!(
        switched_when_not_paid.abilities[0].contains(
            "Effect::PlayerMayPayManaEachThenElse { player: PlayerRel::You, \
             each: mana!(\"{1}{G}\"), times: Amount::Fixed(1), paid: &["
        ),
        "{:?}",
        switched_when_not_paid.abilities
    );

    let cond_counter = read(
        "Name:FlameRebuke\nManaCost:R\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | ConditionDefined$ Targeted | \
         ConditionPresent$ Spell.Blue",
    );
    assert!(
        cond_counter.abilities[0].contains(
            "Effect::IfTargetMatches { filter: &COND1, then: &[Effect::CounterTargetSpell] }"
        ),
        "{:?}",
        cond_counter.abilities
    );

    let kicked_counter = read(
        "Name:ScaledNegate\nManaCost:1 U\nTypes:Instant\nK:Kicker:2\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | ConditionCheckSVar$ Y | \
         ConditionSVarCompare$ LEX\n\
         SVar:X:Count$Kicked.4.2\nSVar:Y:Targeted$CardManaCost",
    );
    assert!(
        kicked_counter.abilities[0].contains("Effect::IfKicked { then: &[Effect::IfTargetMatches { filter: &Filter::CmcAtMost(4), then: &[Effect::CounterTargetSpell] }], otherwise: &[Effect::IfTargetMatches { filter: &Filter::CmcAtMost(2), then: &[Effect::CounterTargetSpell] }] }"),
        "{:?}",
        kicked_counter.abilities
    );

    // Soundness refusal pins:
    for bad in [
        // Line condition beside two-branch `UnlessResolveSubs$` gates the offer, not just `paid`.
        "Name:BadCondUnless\nManaCost:1 G\nTypes:Creature\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Land.YouCtrl | \
         TriggerZones$ Battlefield | Execute$ TrigPay\n\
         SVar:TrigPay:DB$ Draw | Defined$ You | NumCards$ 1 | ConditionPresent$ Creature.YouCtrl | \
         ConditionCompare$ GE2 | UnlessCost$ 1 G | UnlessPayer$ You | UnlessSwitched$ True | \
         UnlessResolveSubs$ WhenNotPaid | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | Defined$ You | LifeAmount$ 1",
        // Non-mana cost with two-branch `UnlessResolveSubs$`.
        "Name:BadNonManaUnless\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | \
         Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ 1 | UnlessCost$ Sac<1/Creature> | \
         UnlessPayer$ You | UnlessSwitched$ True | UnlessResolveSubs$ WhenNotPaid | \
         SubAbility$ DBSac\n\
         SVar:DBSac:DB$ Sacrifice | SacValid$ Self",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave29_modal_mana_conditions_activations_and_mana_cache() {
    let reduce_cards = [
        (
            "Name:WillAvatar\nManaCost:6 U U\nTypes:Creature Avatar\nPT:5/6\n\
             S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 6 | EffectZone$ All | \
             CheckSVar$ X | SVarCompare$ EQ0\nSVar:X:PlayerCountOpponents$LowestCardsInHand",
            "Condition::OpponentHasNoCardsInHand",
        ),
        (
            "Name:Retribution\nManaCost:4 W W\nTypes:Sorcery\n\
             S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 2 | EffectZone$ All | \
             CheckSVar$ X\nSVar:X:PlayerCountPlayers$HasPropertyattackedYouTheirLastTurn\n\
             A:SP$ DestroyAll | ValidCards$ Creature",
            "Condition::PlayerAttackedYouLastTurn",
        ),
        (
            "Name:HalfLifeWrath\nManaCost:4 B B\nTypes:Sorcery\n\
             S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 2 | EffectZone$ All | \
             CheckSVar$ X\nSVar:X:PlayerCountPlayers$ConditionLEY LifeTotal\n\
             SVar:Y:PlayerCountDefinedPlayer.PlayerUID_RelativePlayerUID$StartingLife/HalfDown\n\
             A:SP$ DestroyAll | ValidCards$ Creature",
            "Condition::AnyPlayerLifeAtMostHalfStarting",
        ),
        (
            "Name:KinDiscount\nManaCost:4 U\nTypes:Instant\n\
             S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 2 | EffectZone$ All | \
             CheckSVar$ X | SVarCompare$ GE2\nSVar:X:Count$MostProminentCreatureType Creature.YouCtrl\n\
             A:SP$ Draw | NumCards$ 1",
            "Condition::YouControlSharingCreatureType(2)",
        ),
    ];
    for (script, expected) in reduce_cards {
        let body = read(script);
        assert!(
            body.abilities[0].contains(expected),
            "expected `{expected}` in {:?}",
            body.abilities
        );
    }

    let active_hand = read(
        "Name:HandCage\nManaCost:2\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Opponent | TriggerZones$ Battlefield | \
         IsPresent$ Card.ActivePlayerCtrl | PresentZone$ Hand | PresentCompare$ LE2 | Execute$ D\n\
         SVar:D:DB$ DealDamage | Defined$ TriggeredPlayer | NumDmg$ 2",
    );
    assert!(
        active_hand.abilities[0].contains(
            "Condition::AmountCompare { left: &Amount::HandSize(PlayerRel::ActivePlayer), \
             op: AmountCmp::AtMost, right: &Amount::Fixed(2) }"
        ),
        "{:?}",
        active_hand.abilities
    );

    let self_present = read(
        "Name:StrikeDino\nManaCost:3 R\nTypes:Creature Dinosaur\nPT:3/3\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ Card.Self+withFirst Strike | \
         PresentCompare$ EQ0 | Execute$ TrigPut\n\
         SVar:TrigPut:DB$ PutCounter | Defined$ Self | CounterType$ First Strike | CounterNum$ 1\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ Card.Self+withFirst Strike | \
         PresentCompare$ EQ1 | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | Defined$ Self | KW$ Double Strike",
    );
    assert!(
        self_present.abilities[0].contains(
            "Condition::Not(&Condition::SourceMatches(&Filter::HasKeyword(KeywordSet::FIRST_STRIKE)))"
        ) && !self_present.abilities[0].contains("KeywordSet::KeywordSet::")
            && self_present.abilities[1].contains(
                "Condition::SourceMatches(&Filter::HasKeyword(KeywordSet::FIRST_STRIKE))"
            ),
        "{:?}",
        self_present.abilities
    );

    let mana_cache = read(
        "Name:SharedManaPool\nManaCost:1 R R\nTypes:Enchantment\n\
         A:AB$ Mana | Cost$ SubCounter<1/CHARGE> | Produced$ C | Activator$ Player | \
         PlayerTurn$ True | ActivationPhases$ Upkeep->Main2",
    );
    assert_eq!(
        mana_cache.abilities,
        [
            "mana_ability!(cost!(RemoveCounterSelf { kind: CounterKind::Charge, n: 1 }), \
             &[Effect::mana(ManaColor::Colorless, 1)], \
             zone = ActivationZone::BattlefieldAnyPlayer, \
             condition = Some(Condition::All(&[Condition::YourTurn, \
             Condition::BeforeStep(StepKind::End)])))"
        ]
    );

    let reset_spell = read(
        "Name:UntapWindow\nManaCost:U U\nTypes:Instant\n\
         A:SP$ UntapAll | ValidCards$ Land.YouCtrl | OpponentTurn$ True | \
         CheckSVar$ Count$FinishedUpkeepsThisTurn",
    );
    assert_eq!(
        reset_spell.abilities,
        [
            "spell!(&[Effect::UntapAll { filter: &Filter::YOUR_LAND }], \
             condition = Some(Condition::All(&[Condition::OpponentsTurn, \
             Condition::Not(&Condition::BeforeStep(StepKind::Draw))])))"
        ]
    );

    let act_checks = [
        (
            "Name:GraveReturner\nManaCost:1 B R\nTypes:Creature Zombie\nPT:3/2\n\
             A:AB$ ChangeZone | Cost$ B R | Origin$ Graveyard | Destination$ Battlefield | \
             ActivationZone$ Graveyard | CheckSVar$ X\n\
             SVar:X:PlayerCountOpponents$HasPropertywasDealtNonCombatDamageThisTurn",
            "Condition::AmountAtLeast(Amount::NonCombatDamageDealtToOpponentsThisTurn, 1)",
        ),
        (
            "Name:EmptyHandFlip\nManaCost:no cost\nTypes:Land\n\
             A:AB$ Draw | Cost$ 2 B T | NumCards$ 1 | CheckSVar$ X\n\
             SVar:X:PlayerCount$HasPropertyHasCardsInHand_Card_LE1",
            "Condition::APlayerHandSizeAtMost(1)",
        ),
    ];
    for (script, expected) in act_checks {
        let body = read(script);
        assert!(
            body.abilities[0].contains(expected),
            "expected `{expected}` in {:?}",
            body.abilities
        );
    }
}

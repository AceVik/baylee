//! Synthetic tests for Wave 2 & Wave 3 scriptgen unlock rules.

use super::*;

#[test]
fn reflexive_exile_watches_the_zone_the_target_came_from() {
    let script = "Name:Grave Sigil\nTypes:Sorcery\nManaCost:1 B\n\
         A:SP$ ChangeZone | ValidTgts$ Creature | Origin$ Graveyard | Destination$ Exile | RememberChanged$ True | SubAbility$ Reward\n\
         SVar:Reward:DB$ ImmediateTrigger | ConditionDefined$ Remembered | ConditionPresent$ Card | Execute$ Drain\n\
         SVar:Drain:DB$ GainLife | Defined$ You | LifeAmount$ 3\n";
    let graveyard = &read(script).abilities[0];
    assert!(
        graveyard.contains("TargetSpec::CardInGraveyard"),
        "{graveyard}"
    );
    assert!(
        graveyard.contains("ReflexiveWhen::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::Any))"),
        "{graveyard}"
    );

    let battlefield =
        &read(&script.replace("Origin$ Graveyard", "Origin$ Battlefield")).abilities[0];
    assert!(
        battlefield
            .contains("ReflexiveWhen::ThisWay(ThisWay::ExiledFromBattlefield(&Filter::Any))"),
        "{battlefield}"
    );
}

#[test]
fn enforced_keywords_and_parameterized_keywords_lower_cleanly() {
    let kw = read(
        "Name:KeywordTest\nTypes:Creature\nPT:2/2\n\
         K:Infect\nK:Flanking\nK:Undying\nK:Persist\nK:Intimidate\n\
         K:Split second\nK:Phasing\nK:Rebound\nK:Ascend\nK:Daybound\nK:Nightbound",
    );
    for expected in [
        "KeywordSet::INFECT",
        "KeywordSet::FLANKING",
        "KeywordSet::UNDYING",
        "KeywordSet::PERSIST",
        "KeywordSet::INTIMIDATE",
        "KeywordSet::SPLIT_SECOND",
        "KeywordSet::PHASING",
        "KeywordSet::REBOUND",
        "KeywordSet::ASCEND",
        "KeywordSet::DAYBOUND",
        "KeywordSet::NIGHTBOUND",
    ] {
        assert!(
            kw.keywords.iter().any(|k| k == expected),
            "missing {expected}"
        );
    }

    let ward = read("Name:W\nTypes:Creature\nPT:2/2\nK:Ward:2");
    assert_eq!(ward.abilities, ["AbilityDef::Ward { mana: 2 }"]);
    assert!(refused("Name:W\nTypes:Creature\nPT:2/2\nK:Ward:11"));
    let ward_wb = read("Name:W\nTypes:Creature\nPT:2/2\nK:Ward:Waterbend<4>");
    assert_eq!(ward_wb.abilities, ["AbilityDef::WardWaterbend { mana: 4 }"]);

    let crew = read("Name:V\nTypes:Artifact Vehicle\nPT:4/4\nK:Crew:3");
    assert_eq!(crew.abilities, ["crew!(3)"]);

    let saddle = read("Name:M\nTypes:Creature Mount\nPT:3/3\nK:Saddle:2");
    assert_eq!(saddle.abilities, ["saddle!(2)"]);

    let toxic = read("Name:T\nTypes:Creature\nPT:1/1\nK:Toxic:2");
    assert_eq!(toxic.abilities, ["AbilityDef::Toxic { poison: 2 }"]);
    assert!(refused("Name:T\nTypes:Creature\nPT:1/1\nK:Toxic:0"));

    let partner = read("Name:P\nTypes:Legendary Creature\nPT:2/2\nK:Partner");
    assert!(partner.has_partner);
    assert!(refused(
        "Name:P\nTypes:Legendary Creature\nPT:2/2\nK:Partner:Character select"
    ));

    let engines = read("Name:E\nTypes:Artifact\nK:Start your engines!");
    assert_eq!(engines.abilities, ["AbilityDef::StartYourEngines"]);
}

#[test]
fn face_cost_mechanics_and_ability_keywords() {
    let convoke = read("Name:C\nManaCost:3 G\nTypes:Sorcery\nK:Convoke\nA:SP$ Draw | NumCards$ 1");
    assert!(convoke.convoke);

    let delve = read("Name:D\nManaCost:5 U\nTypes:Sorcery\nK:Delve\nA:SP$ Draw | NumCards$ 2");
    assert!(delve.delve);

    let improvise =
        read("Name:I\nManaCost:4 U\nTypes:Instant\nK:Improvise\nA:SP$ Draw | NumCards$ 1");
    assert!(improvise.improvise);

    let rep =
        read("Name:R\nManaCost:1 U\nTypes:Instant\nK:Replicate:1 U\nA:SP$ Draw | NumCards$ 1");
    assert_eq!(rep.replicate.as_deref(), Some("Some(mana!(\"{1}{U}\"))"));
    assert!(refused(
        "Name:R\nManaCost:1 U\nTypes:Instant\nK:Replicate:PayLife<2>\nA:SP$ Draw | NumCards$ 1"
    ));

    let disg = read("Name:Disg\nManaCost:2 G\nTypes:Creature\nPT:3/3\nK:Disguise:1 G");
    assert_eq!(disg.disguise.as_deref(), Some("Some(mana!(\"{1}{G}\"))"));

    let exalted = read("Name:Ex\nTypes:Creature\nPT:1/1\nK:Exalted");
    assert!(
        exalted.abilities[0].contains("Trigger::AttacksAlone(&Filter::YOUR_CREATURE)")
            && exalted.abilities[0].contains("Effect::PumpEventObject")
    );

    let cascade =
        read("Name:Cas\nManaCost:4 R\nTypes:Sorcery\nK:Cascade\nA:SP$ Draw | NumCards$ 1");
    assert!(
        cascade
            .abilities
            .iter()
            .any(|a| a == "triggered!(Trigger::SpellCast(&Filter::This), &[Effect::Cascade])")
    );

    let rampage = read("Name:Ramp\nTypes:Creature\nPT:3/3\nK:Rampage:2");
    assert!(
        rampage.abilities[0].contains("Trigger::Rampage")
            && rampage.abilities[0].contains("factor: 2")
    );

    let evoke = read(
        "Name:Ev\nManaCost:4 U\nTypes:Creature\nPT:2/2\nK:Evoke:2 U\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 2",
    );
    assert_eq!(evoke.alternative_costs.len(), 1);
    assert!(
        evoke
            .abilities
            .iter()
            .any(|a| a == "triggered!(Trigger::EntersBattlefieldEvoked, &[Effect::SacrificeSelf])")
    );
    // Coexistence of Evoke with another AlternativeCost is refused.
    assert!(refused(
        "Name:Ev2\nManaCost:4 U\nTypes:Creature\nPT:2/2\nK:Evoke:2 U\n\
         S:Mode$ AlternativeCost | ValidSA$ Spell.Self | Cost$ 0"
    ));
}

#[test]
fn saga_chapters_lower_in_order() {
    let saga = read(
        "Name:Story\nManaCost:2 W\nTypes:Enchantment Saga\n\
         K:Chapter:3:Ch1,Ch2,Ch3\n\
         SVar:Ch1:DB$ GainLife | LifeAmount$ 2\n\
         SVar:Ch2:DB$ Draw | NumCards$ 1\n\
         SVar:Ch3:DB$ Destroy | ValidTgts$ Creature",
    );
    assert_eq!(saga.abilities.len(), 3);
    assert_eq!(saga.abilities[0], "chapter!(1, &[Effect::gain_life(2)])");
    assert_eq!(saga.abilities[1], "chapter!(2, &[Effect::draw(1)])");
    assert!(
        saga.abilities[2].starts_with("chapter!(3, &[Effect::destroy(")
            && saga.abilities[2].contains("targets = Some(TargetReq::one(")
    );
    // Read Ahead + grouped multi-chapter sagas + second_targets lower cleanly.
    let read_ahead = read(
        "Name:Story2\nManaCost:2 W\nTypes:Enchantment Saga\n\
         K:Read ahead\nK:Chapter:3:Ch1,Ch1,Ch2\n\
         SVar:Ch1:DB$ Draw | NumCards$ 1\n\
         SVar:Ch2:DB$ Destroy | ValidTgts$ Artifact | SubAbility$ DBKill2\n\
         SVar:DBKill2:DB$ Destroy | ValidTgts$ Enchantment",
    );
    assert!(
        read_ahead
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::READ_AHEAD"),
        "{:?}",
        read_ahead.keywords
    );
    assert_eq!(
        read_ahead.abilities[0],
        "chapters!(&[1, 2], &[Effect::draw(1)])"
    );
    assert!(
        read_ahead.abilities[1].starts_with("chapter!(3, &[Effect::destroy(")
            && read_ahead.abilities[1].contains("targets = Some(TargetReq::one(")
            && read_ahead.abilities[1].contains("second_targets = Some(TargetReq::one("),
        "{}",
        read_ahead.abilities[1]
    );
}

#[test]
fn modal_charms_activated_triggered_and_min_charm_num() {
    // MinCharmNum$ 1 | CharmNum$ 3 with <= 2 targeting modes (2nd is objects-only).
    let multi = read(
        "Name:Command\nManaCost:2 W W\nTypes:Sorcery\n\
         A:SP$ Charm | CharmNum$ 3 | MinCharmNum$ 1 | Choices$ M1,M2,M3\n\
         SVar:M1:DB$ GainLife | LifeAmount$ 3\n\
         SVar:M2:DB$ DealDamage | ValidTgts$ Player | NumDmg$ 2\n\
         SVar:M3:DB$ Destroy | ValidTgts$ Artifact",
    );
    assert!(
        multi.abilities[0].contains("ModeCount { min: 1, max: 3 }"),
        "{}",
        multi.abilities[0]
    );

    // Multi-mode charm whose 2nd targeting mode targets a player is valid under
    // Wave 8a's `shapes.rs::modes_fault` (<= 16 target clauses across <= 8 modes).
    let two_target_modes = read(
        "Name:PlayerCommand\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ Charm | CharmNum$ 2 | Choices$ M1,M2\n\
         SVar:M1:DB$ Destroy | ValidTgts$ Artifact\n\
         SVar:M2:DB$ DealDamage | ValidTgts$ Player | NumDmg$ 2",
    );
    assert!(
        two_target_modes.abilities[0].contains("ModeCount::TWO"),
        "{}",
        two_target_modes.abilities[0]
    );

    // Multi-mode charm exceeding 8 modes / 16 target clauses violates `modes_fault` and refuses.
    assert!(refused(
        "Name:OverstuffedCommand\nManaCost:5 R\nTypes:Sorcery\n\
         A:SP$ Charm | CharmNum$ 2 | Choices$ M1,M2,M3,M4,M5,M6,M7,M8,M9\n\
         SVar:M1:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M2:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M3:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M4:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M5:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M6:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M7:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M8:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1\n\
         SVar:M9:DB$ DealDamage | ValidTgts$ Creature | NumDmg$ 1"
    ));

    // Modal activated ability (`AB$ Charm`).
    let act = read(
        "Name:Staff\nManaCost:2\nTypes:Artifact\n\
         A:AB$ Charm | Cost$ T | Choices$ M1,M2\n\
         SVar:M1:DB$ GainLife | LifeAmount$ 1\n\
         SVar:M2:DB$ Scry | ScryNum$ 1",
    );
    assert!(act.abilities[0].starts_with("modal_activated!(Cost::TAP, &["));

    // Modal triggered ability (`DB$ Charm` in `Execute$`).
    let trig = read(
        "Name:Beacon\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigCharm\n\
         SVar:TrigCharm:DB$ Charm | Choices$ M1,M2\n\
         SVar:M1:DB$ GainLife | LifeAmount$ 2\n\
         SVar:M2:DB$ Draw | NumCards$ 1",
    );
    assert!(trig.abilities[0].starts_with("modal_triggered!(Trigger::ETB, &["));
}

#[test]
fn dig_impulse_draw_and_exile_play_permissions() {
    let impulse = read(
        "Name:ImpulseDraw\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | RememberObjects$ Remembered | Duration$ UntilTheEndOfYourNextTurn | StaticAbilities$ MayPlay | SubAbility$ DBCleanup\n\
         SVar:MayPlay:Mode$ Continuous | Affected$ Card.IsRemembered | AffectedZone$ Exile | MayPlay$ True\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        impulse.abilities[0].contains("Effect::ExileTopToPlay")
            && impulse.abilities[0].contains("count: 2")
            && impulse.abilities[0].contains("PlayWindow::ThroughYourNextTurn")
            && impulse.abilities[0].contains("spell_types: None"),
        "{}",
        impulse.abilities[0]
    );

    let nonland = read(
        "Name:NonlandCast\nManaCost:R\nTypes:Sorcery\n\
         A:SP$ Dig | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ MayPlay\n\
         SVar:MayPlay:Mode$ Continuous | Affected$ Card.IsRemembered+nonLand | AffectedZone$ Exile | MayPlay$ True",
    );
    assert!(
        nonland.abilities[0]
            .contains("Effect::ExileTopMayCast { who: PlayerRel::You, nonland_only: true }"),
        "{}",
        nonland.abilities[0]
    );
}

#[test]
fn counters_proliferate_transform_and_pump_extensions() {
    let put_all = read(
        "Name:Boost\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ PutCounterAll | ValidCards$ Creature.YouCtrl | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(put_all.abilities[0].contains("Effect::AddCounterFilter"));

    let energy = read(
        "Name:Charge\nManaCost:U\nTypes:Instant\n\
         A:SP$ PutCounter | Defined$ You | CounterType$ ENERGY | CounterNum$ 3",
    );
    assert!(
        energy.abilities[0]
            .contains("Effect::Energy { who: PlayerRel::You, amount: Amount::Fixed(3) }")
    );

    let prolif = read("Name:Spread\nManaCost:2 U\nTypes:Sorcery\nA:SP$ Proliferate");
    assert_eq!(prolif.abilities, ["spell!(&[Effect::Proliferate])"]);

    let transform = read(
        "Name:Flipper\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         A:AB$ SetState | Cost$ 3 | Defined$ Self | Mode$ Transform",
    );
    assert!(transform.abilities[0].contains("Effect::TransformSource"));

    let switch_pt = read(
        "Name:Amoeba\nManaCost:1 U\nTypes:Creature\nPT:1/3\n\
         A:AB$ Pump | Cost$ Discard<1/Card> | Defined$ Self | KW$ HIDDEN CARDNAME's power and toughness are switched",
    );
    assert!(switch_pt.abilities[0].contains("Modifier::SwitchPT"));

    let pump_player = read(
        "Name:Day\nManaCost:2 W\nTypes:Instant\n\
         A:SP$ PumpAll | ValidTgts$ Player | ValidCards$ Creature | NumAtt$ +1 | NumDef$ +1",
    );
    assert!(
        pump_player.abilities[0].contains("controlled_by: Some(PlayerRel::Chosen)"),
        "{}",
        pump_player.abilities[0]
    );

    let chaos = read(
        "Name:Chaos\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ Effect | StaticAbilities$ NoBlock\n\
         SVar:NoBlock:Mode$ Continuous | Affected$ Creature | AddHiddenKeyword$ CARDNAME can't block.",
    );
    assert!(
        chaos.abilities[0].contains("Modifier::CantBlock(&Filter::Any)"),
        "{}",
        chaos.abilities[0]
    );

    let exile_gy = read(
        "Name:Crypt\nManaCost:0\nTypes:Artifact\n\
         A:AB$ ChangeZoneAll | Cost$ T Sac<1/CARDNAME> | ValidTgts$ Player | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card",
    );
    assert!(
        exile_gy.abilities[0].contains("Effect::ExileGraveyard { player: PlayerRel::Chosen }"),
        "{}",
        exile_gy.abilities[0]
    );
}

#[test]
fn new_triggers_and_svar_conditions() {
    let atk = read(
        "Name:Raid\nTypes:Creature\nPT:2/2\n\
         T:Mode$ AttackersDeclared | AttackingPlayer$ You | ValidAttackers$ Creature.YouCtrl | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(atk.abilities[0].contains("Trigger::OneOrMoreAttack("));

    let atk3 = read(
        "Name:Battalion\nTypes:Creature\nPT:2/2\n\
         T:Mode$ AttackersDeclared | AttackingPlayer$ You | ValidAttackersAmount$ GE3 | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(atk3.abilities[0].contains("Trigger::AttackWithAtLeast(3)"));

    let life = read(
        "Name:Soul\nTypes:Creature\nPT:2/2\n\
         T:Mode$ LifeGained | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigCounter\n\
         SVar:TrigCounter:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(life.abilities[0].contains("Trigger::GainsLife(PlayerRel::You)"));

    let disc = read(
        "Name:OppDiscard\nTypes:Creature\nPT:4/4\n\
         T:Mode$ Discarded | ValidCard$ Card.Self | ValidCause$ SpellAbility.OppCtrl | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(disc.abilities[0].contains("Trigger::DiscardedThisByOpponent"));

    let morbid = read(
        "Name:MorbidEnd\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ X | SVarCompare$ GE1 | Execute$ TrigDraw\n\
         SVar:X:Count$ThisTurnEntered_Graveyard_from_Battlefield_Creature\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        morbid.abilities[0].contains("Condition::CreaturesDiedThisTurnAtLeast(1)"),
        "{}",
        morbid.abilities[0]
    );

    let metal = read(
        "Name:Metal\nTypes:Creature\nPT:2/2\n\
         S:Mode$ Continuous | Affected$ Card.Self | AddPower$ 2 | Condition$ Metalcraft",
    );
    assert!(
        metal.abilities[0].contains("Condition::ControlCount(&Filter::ARTIFACT, 3)"),
        "{}",
        metal.abilities[0]
    );

    let x_cond = read(
        "Name:XCheck\nManaCost:X U\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 1 | SubAbility$ Bonus\n\
         SVar:Bonus:DB$ GainLife | LifeAmount$ 3 | ConditionCheckSVar$ X | ConditionSVarCompare$ GE5\n\
         SVar:X:Count$xPaid",
    );
    assert!(x_cond.abilities[0].contains("Condition::XAtLeast(5)"));
}

#[test]
fn wave4_drift_fixes() {
    // 1) ControlledBy TriggeredPlayer under Phase trigger -> ControlledByActivePlayer.
    let phase_count = read(
        "Name:PhaseCheck\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | TriggerZones$ Battlefield | Execute$ TrigDmg\n\
         SVar:TrigDmg:DB$ DealDamage | Defined$ TriggeredPlayer | NumDmg$ X\n\
         SVar:X:Count$Valid Mountain.ControlledBy TriggeredPlayer",
    );
    assert!(
        phase_count
            .statics
            .contains("Filter::ControlledByActivePlayer"),
        "{}",
        phase_count.statics
    );
    let phase_tgt = read(
        "Name:PhaseTap\nManaCost:4 W\nTypes:Creature\nPT:3/3\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ Opponent | TriggerZones$ Battlefield | Execute$ TrigTap\n\
         SVar:TrigTap:DB$ Tap | ValidTgts$ Creature.ControlledBy TriggeredPlayer",
    );
    assert!(
        phase_tgt
            .statics
            .contains("Filter::ControlledByActivePlayer"),
        "{}",
        phase_tgt.statics
    );
    // Refused outside Phase triggers.
    assert!(refused(
        "Name:BadControlledBy\nManaCost:W\nTypes:Sorcery\n\
         A:SP$ Tap | ValidTgts$ Creature.ControlledBy TriggeredPlayer"
    ));

    // 2) DB$ Bookkeeping | ForgetImprinted$ cleanup trigger is ignored cleanly.
    let imprint = read(
        "Name:Imprinter\nManaCost:3\nTypes:Artifact\n\
         T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | OptionalDecider$ You | Execute$ TrigExile\n\
         SVar:TrigExile:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Card | Imprint$ True\n\
         T:Mode$ ChangesZone | ValidCard$ Card.IsImprinted+ExiledWithSource | Origin$ Exile | Static$ True | Execute$ DBForget\n\
         SVar:DBForget:DB$ Bookkeeping | ForgetImprinted$ TriggeredCard\n\
         T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Battlefield | Destination$ Any | Static$ True | Execute$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearImprinted$ True",
    );
    assert_eq!(imprint.abilities.len(), 1);

    // 3) Standalone SP$ TargetOnly lowers to no-op PumpTarget (+0/+0).
    let target_only = read(
        "Name:PointAt\nManaCost:0\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Permanent",
    );
    assert!(
        target_only.abilities[0].contains("Effect::PumpTarget")
            && target_only.abilities[0].contains("TargetSpec::Object(&Filter::Any)"),
        "{}",
        target_only.abilities[0]
    );

    // 4) OptionalDecider$ You + DB$ TapOrUntap emits a single MayDo, never double-nested.
    let toggle = read(
        "Name:ToggleSpirit\nManaCost:3 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ SpellCast | ValidCard$ Wizard | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | OptionalDecider$ You | Execute$ TrigToggle\n\
         SVar:TrigToggle:DB$ TapOrUntap | ValidTgts$ Creature",
    );
    assert_eq!(
        toggle.abilities[0].matches("Effect::MayDo").count(),
        1,
        "{}",
        toggle.abilities[0]
    );
}

#[test]
fn wave4_fight_bite_and_poison() {
    // 5) Two-target Fight (with TargetUnique + up_to_one) and self-ETB Fight.
    let fight_two = read(
        "Name:DuelSpell\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ DBFight\n\
         SVar:DBFight:DB$ Fight | Defined$ ParentTarget | ValidTgts$ Creature | TargetUnique$ True | TargetMin$ 0 | TargetMax$ 1",
    );
    assert!(
        fight_two.abilities[0]
            .contains("Effect::Fight { fighter: TargetSlot::First, foe: TargetSlot::Second }")
            && fight_two.abilities[0].contains("second_targets = Some(TargetReq::up_to_one(")
            && fight_two
                .statics
                .contains("Filter::Not(&Filter::Reference)"),
        "{}\n{}",
        fight_two.statics,
        fight_two.abilities[0]
    );

    let etb_fight = read(
        "Name:Fighter\nManaCost:3 G\nTypes:Creature\nPT:4/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigFight\n\
         SVar:TrigFight:DB$ Fight | Defined$ TriggeredCardLKICopy | ValidTgts$ Creature.OppCtrl | TargetMin$ 0 | TargetMax$ 1",
    );
    assert!(
        etb_fight.abilities[0]
            .contains("Effect::Fight { fighter: TargetSlot::This, foe: TargetSlot::First }")
            && etb_fight.abilities[0].contains("targets = Some(TargetReq::up_to_one("),
        "{}",
        etb_fight.abilities[0]
    );

    // 6) Bite spell + Poison follow-up + self-bite + EventObjectDealsDamage*.
    let bite = read(
        "Name:ToxicBite\nManaCost:1 G\nTypes:Instant\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ DBDmg\n\
         SVar:DBDmg:DB$ DealDamage | ValidTgts$ Creature.YouDontCtrl | DamageSource$ ParentTarget | NumDmg$ X | SubAbility$ DBPoison\n\
         SVar:DBPoison:DB$ Poison | Defined$ Player.Opponent | Num$ 1\n\
         SVar:X:ParentTargeted$CardPower",
    );
    assert!(
        bite.abilities[0].contains(
            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::Second }"
        ) && bite.abilities[0]
            .contains("Effect::Poison { who: PlayerRel::Opponent, amount: Amount::Fixed(1) }"),
        "{}",
        bite.abilities[0]
    );

    let self_bite = read(
        "Name:SelfHit\nManaCost:R W\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Creature | DamageSource$ Targeted | NumDmg$ X\n\
         SVar:X:Targeted$CardPower",
    );
    assert!(
        self_bite.abilities[0].contains(
            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::First }"
        ),
        "{}",
        self_bite.abilities[0]
    );

    let surge = read(
        "Name:Surge\nManaCost:4 R\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigDmg\n\
         SVar:TrigDmg:DB$ DealDamage | ValidTgts$ Any | NumDmg$ X | DamageSource$ TriggeredCard\n\
         SVar:X:TriggeredCard$CardPower",
    );
    assert!(
        surge.abilities[0].contains(
            "Effect::EventObjectDealsDamageEqualToPower { target: TargetSpec::AnyTarget }"
        ),
        "{}",
        surge.abilities[0]
    );

    let fixed_ev = read(
        "Name:Bow\nManaCost:2\nTypes:Artifact\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigDmg\n\
         SVar:TrigDmg:DB$ DealDamage | Defined$ Opponent | NumDmg$ 1 | DamageSource$ TriggeredCardLKICopy",
    );
    assert!(
        fixed_ev.abilities[0].contains(
            "Effect::EventObjectDealsDamage { amount: Amount::Fixed(1), target: TargetSpec::Player(PlayerRel::Opponent) }"
        ),
        "{}",
        fixed_ev.abilities[0]
    );

    let unblock_poison = read(
        "Name:Mosquito\nManaCost:1 B\nTypes:Creature\nPT:0/1\n\
         T:Mode$ AttackerUnblocked | ValidCard$ Card.Self | Execute$ TrigPoison\n\
         SVar:TrigPoison:DB$ Poison | Defined$ TriggeredDefendingPlayer | Num$ 1",
    );
    assert!(
        unblock_poison.abilities[0].contains(
            "Effect::Poison { who: PlayerRel::DefendingPlayer, amount: Amount::Fixed(1) }"
        ),
        "{}",
        unblock_poison.abilities[0]
    );
}

#[test]
fn wave5_amounts_statics_and_counters() {
    // 1) Arithmetic suffixes and new base counts.
    let double_x = read(
        "Name:Twice\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ Y\n\
         SVar:Y:Count$xPaid/Times.2",
    );
    assert!(double_x.abilities[0].contains("Amount::DoubleX"));

    let arith = read(
        "Name:HalfPlus\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ GainLife | LifeAmount$ Z\n\
         SVar:X:Count$Valid Creature.YouCtrl/HalfDown\n\
         SVar:Z:SVar$X/Plus.1",
    );
    assert!(
        arith.abilities[0].contains("Amount::Plus { base: &Amount::Half {"),
        "{}",
        arith.abilities[0]
    );

    let players = read(
        "Name:EachOpp\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ GainLife | LifeAmount$ X\n\
         SVar:X:PlayerCountOpponents$Amount",
    );
    assert!(
        players.abilities[0].contains("Amount::Players(PlayerRel::Opponent)"),
        "{}",
        players.abilities[0]
    );

    // 2) Single-sided CDA (`*/4` and `2/1+*`) and `CardTypesInAllGraveyards`.
    let half_cda = read(
        "Name:StarFour\nManaCost:2 G\nTypes:Creature\nPT:*/4\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X\n\
         SVar:X:Count$Valid Creature.YouCtrl",
    );
    assert!(
        half_cda.abilities[0].contains("Modifier::CharacteristicPTSeparate")
            && half_cda.abilities[0].contains("toughness: PtCount::Fixed(4)"),
        "{}",
        half_cda.abilities[0]
    );

    let goyf = read(
        "Name:GraveStar\nManaCost:1 G\nTypes:Creature\nPT:*/1+*\n\
         S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ X | SetToughness$ Y\n\
         SVar:X:Count$ValidGraveyard Card$CardTypes\n\
         SVar:Y:SVar$X/Plus.1",
    );
    assert!(
        goyf.abilities[0].contains("PtCount::CardTypesInAllGraveyards")
            && goyf.abilities[0].contains("toughness_plus: 1"),
        "{}",
        goyf.abilities[0]
    );

    // 3) Dynamic static P/T bonus (positive & negative) + single-sided SetToughness.
    let dyn_anthem = read(
        "Name:DynamicLord\nManaCost:2 G\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddPower$ X | AddToughness$ -X\n\
         SVar:X:Count$Domain",
    );
    assert!(
        dyn_anthem.abilities[0].contains("Modifier::ModifyPTByAmount")
            && dyn_anthem.abilities[0].contains("Amount::BasicLandTypesAmong(&Filter::YOUR_LAND)")
            && dyn_anthem.abilities[0].contains("Amount::Negated("),
        "{}",
        dyn_anthem.abilities[0]
    );

    // 4) Stun / Shield / Finality / Defense counters + ValidTgtsDesc label guard.
    let stun = read(
        "Name:FreezeTap\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ PutCounter | ValidTgts$ Creature | ValidTgtsDesc$ target creature | CounterType$ STUN | CounterNum$ 1",
    );
    assert!(stun.abilities[0].contains("CounterKind::Stun"));
    assert!(refused(
        "Name:OrphanDesc\nManaCost:U\nTypes:Instant\n\
         A:SP$ Draw | NumCards$ 1 | ValidTgtsDesc$ target creature"
    ));
}

#[test]
fn wave5_effects_blink_support_adapt_attach_and_reanimate() {
    // 1) SuppressUntap (Pump + PumpAll) and MustBeBlockedByAllAble + AsLongAsControl.
    let freeze = read(
        "Name:Chiller\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | Duration$ Permanent | KW$ HIDDEN This card doesn't untap during your next untap step.",
    );
    assert!(
        freeze.abilities[0].contains("Effect::SuppressUntap")
            && freeze.abilities[0].contains("steps: 1"),
        "{}",
        freeze.abilities[0]
    );

    let freeze_all = read(
        "Name:Blizzard\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ PumpAll | ValidCards$ Creature.OppCtrl | Duration$ Permanent | KW$ HIDDEN This card doesn't untap during your next untap step.",
    );
    assert!(freeze_all.abilities[0].contains("Effect::SuppressUntap"));

    let lure_pump = read(
        "Name:Taunt\nManaCost:G\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | KW$ HIDDEN All creatures able to block CARDNAME do so.",
    );
    assert!(lure_pump.abilities[0].contains("Modifier::MustBeBlockedByAllAble"));

    // 2) Support, Adapt, Attach.
    let support = read(
        "Name:BolsterAllies\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ PutCounter | Support$ 2",
    );
    assert!(
        support.abilities[0].contains("TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)")
            && support.abilities[0].contains("CounterKind::P1P1"),
        "{}",
        support.abilities[0]
    );

    let adapt = read(
        "Name:Evolver\nManaCost:1 G\nTypes:Creature\nPT:2/2\n\
         A:AB$ PutCounter | Cost$ 2 G | Adapt$ 2",
    );
    assert!(
        adapt.abilities[0]
            .contains("Condition::Not(&Condition::CountersOnSelf(CounterKind::P1P1, 1))")
            && adapt.abilities[0].contains("Amount::Fixed(2)"),
        "{}",
        adapt.abilities[0]
    );

    let attach = read(
        "Name:SnapOn\nManaCost:W\nTypes:Artifact Equipment\n\
         A:AB$ Attach | Cost$ 1 | ValidTgts$ Creature.YouCtrl",
    );
    assert!(attach.abilities[0].contains("Effect::AttachSelf"));

    // 3) Immediate single-target and multi-target Blink (`Effect::Blink` loops
    // over all surviving targets, CR 400.7 / CR 608.2c).
    let blink = read(
        "Name:Flicker\nManaCost:W\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Creature.YouCtrl | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ DBReturn\n\
         SVar:DBReturn:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield | GainControl$ True | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        blink.abilities[0].contains("Effect::Blink")
            && blink.abilities[0].contains("owner_control: false"),
        "{}",
        blink.abilities[0]
    );
    let multi_blink = read(
        "Name:MultiFlicker\nManaCost:2 W\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Creature.YouCtrl | TargetMin$ 0 | TargetMax$ 2 | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ DBReturn\n\
         SVar:DBReturn:DB$ ChangeZone | Defined$ Remembered | Origin$ All | Destination$ Battlefield",
    );
    assert!(
        multi_blink.abilities[0].contains("Effect::Blink")
            && multi_blink.abilities[0].contains("owner_control: true")
            && multi_blink.abilities[0].contains("TargetReq::up_to(")
            && multi_blink.abilities[0].contains(", 2)"),
        "{}",
        multi_blink.abilities[0]
    );

    // 4) Graveyard -> Battlefield tapped / counters / mass reanimate.
    let reanimate = read(
        "Name:RiseTapped\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature | TgtZone$ Graveyard | Tapped$ True | WithCountersType$ FINALITY | WithCountersAmount$ 1",
    );
    assert!(
        reanimate.abilities[0].contains("Effect::GraveyardToBattlefieldModified")
            && reanimate.abilities[0].contains("CounterKind::Finality"),
        "{}",
        reanimate.abilities[0]
    );

    let mass = read(
        "Name:MassRise\nManaCost:5 B B\nTypes:Sorcery\n\
         A:SP$ ChangeZoneAll | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Creature.YouOwn | Tapped$ True",
    );
    assert!(
        mass.abilities[0].contains("Effect::YourGraveyardToBattlefield")
            && mass.abilities[0].contains("tapped: true"),
        "{}",
        mass.abilities[0]
    );
}

#[test]
fn wave5_triggers_zones_and_svar_conditions() {
    // 1) TriggerZones$ Graveyard & Exile + self graveyard IsPresent without PresentPlayer.
    let gy_trig = read(
        "Name:CryptCrawler\nManaCost:1 B\nTypes:Creature\nPT:2/1\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.YouCtrl | TriggerZones$ Graveyard | IsPresent$ Card.StrictlySelf | PresentZone$ Graveyard | Execute$ TrigRet\n\
         SVar:TrigRet:DB$ ChangeZone | Defined$ Self | Origin$ Graveyard | Destination$ Hand",
    );
    assert!(
        gy_trig.abilities[0].contains("zone = TriggerZone::Graveyard")
            && gy_trig.abilities[0].contains("ZoneRef::Graveyard"),
        "{}",
        gy_trig.abilities[0]
    );

    // 2) Drawn with Number$ 2 + SpellCast NthSpellCast & FirstNoncreatureSpellCast.
    let draw2 = read(
        "Name:SecondDraw\nManaCost:1 U\nTypes:Creature\nPT:1/3\n\
         T:Mode$ Drawn | ValidCard$ Card.YouCtrl | Number$ 2 | TriggerZones$ Battlefield | Execute$ TrigCounter\n\
         SVar:TrigCounter:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        draw2.abilities[0].contains("Trigger::NthCardDrawnInTurn { who: PlayerRel::You, n: 2 }"),
        "{}",
        draw2.abilities[0]
    );

    let flurry = read(
        "Name:Flurry\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ SpellCast | ValidCard$ Card.YouCtrl | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ2 | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        flurry.abilities[0]
            .contains("Trigger::NthSpellCast { n: 2, filter: &Filter::ControlledByYou }"),
        "{}",
        flurry.abilities[0]
    );
    // A restricted ValidCard$ counts the spells that match it.
    let second_creature = read(
        "Name:CreatureFlurry\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ SpellCast | ValidCard$ Creature | ValidActivatingPlayer$ You | ActivatorThisTurnCast$ EQ2 | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        format!("{second_creature:?}").contains("Filter::NthMatchingSpellThisTurn(2, "),
        "{second_creature:?}"
    );

    // 3) OneOrMoreDealCombatDamageToPlayer, DealsCombatDamageToPlayerOrPlaneswalker,
    //    TargetedByOpponent with You + permanents, CounterAddedOnce.
    let saboteur = read(
        "Name:TeamHit\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ DamageDoneOnce | CombatDamage$ True | ValidSource$ Creature.YouCtrl | ValidTarget$ Player | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        saboteur.abilities[0].contains("Trigger::OneOrMoreDealCombatDamageToPlayer("),
        "{}",
        saboteur.abilities[0]
    );

    let leo = read(
        "Name:Guard\nManaCost:2 U\nTypes:Creature\nPT:3/3\n\
         T:Mode$ BecomesTarget | ValidTarget$ You,Permanent.YouCtrl+inZoneBattlefield | ValidSource$ SpellAbility.OppCtrl | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        leo.abilities[0].contains("Trigger::TargetedByOpponent")
            && leo.abilities[0].contains("you: true"),
        "{}",
        leo.abilities[0]
    );

    let counter_trig = read(
        "Name:GrowthWatch\nManaCost:1 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ CounterAddedOnce | ValidCard$ Card.Self | CounterType$ P1P1 | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        counter_trig.abilities[0].contains("Trigger::CountersPlaced")
            && counter_trig.abilities[0].contains("CounterKind::P1P1"),
        "{}",
        counter_trig.abilities[0]
    );

    // 4) Generic static_count_expr Condition::AmountAtLeast & CastInstantOrSorceryThisTurn.
    let cond = read(
        "Name:DomainTrigger\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ X | SVarCompare$ GE5 | Execute$ TrigDraw\n\
         SVar:X:Count$Domain\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        cond.abilities[0].contains(
            "Condition::AmountAtLeast(Amount::BasicLandTypesAmong(&Filter::YOUR_LAND), 5)"
        ),
        "{}",
        cond.abilities[0]
    );

    // 5) Branch with svar_condition + Gond Gate Land.OppCtrl (`Filter::ControlledByOpponent`).
    let branch = read(
        "Name:CastCheck\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Branch | BranchConditionSVar$ X | BranchConditionSVarCompare$ GE1 | TrueSubAbility$ D1 | FalseSubAbility$ D2\n\
         SVar:X:Count$ThisTurnCast_Instant.YouCtrl,Sorcery.YouCtrl\n\
         SVar:D1:DB$ Draw | NumCards$ 2\n\
         SVar:D2:DB$ Draw | NumCards$ 1",
    );
    assert!(
        branch.abilities[0].contains("Condition::CastInstantOrSorceryThisTurn"),
        "{}",
        branch.abilities[0]
    );
}

#[test]
fn wave3_trigger_optional_flag_and_prose_you_may() {
    // Explicit `Optional$ Yes` on `ChangesZone` wraps the trigger body in `Effect::MayDo`.
    let opt_yes = read(
        "Name:OptYes\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield \
         | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield \
         | Optional$ Yes | Execute$ TrigBuf | TriggerDescription$ Whenever a creature enters, you may put two counters on it.\n\
         SVar:TrigBuf:DB$ PutCounter | Defined$ TriggeredCardLKICopy | CounterType$ P1P1 | CounterNum$ 2",
    );
    assert!(
        opt_yes.abilities[0].contains("Effect::MayDo { effects: &[Effect::AddCounterFilter"),
        "{}",
        opt_yes.abilities[0]
    );

    // Explicit `Optional$ No` does not wrap; non-boolean `Optional$` is honestly refused.
    let opt_no = read(
        "Name:OptNo\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield \
         | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield \
         | Optional$ No | Execute$ TrigBuf | TriggerDescription$ Whenever a creature enters, put a counter on it.\n\
         SVar:TrigBuf:DB$ PutCounter | Defined$ TriggeredCardLKICopy | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        !opt_no.abilities[0].contains("MayDo"),
        "{}",
        opt_no.abilities[0]
    );
    assert!(refused(
        "Name:OptBad\nManaCost:1 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield \
         | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield \
         | Optional$ Opponent | Execute$ TrigBuf\n\
         SVar:TrigBuf:DB$ GainLife | LifeAmount$ 1"
    ));

    // Single-clause prose ", you may ..." without `OptionalDecider$` wraps in `MayDo`.
    let prose_single = read(
        "Name:ProseSingle\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield \
         | ValidCard$ Creature.powerGE5+YouCtrl | TriggerZones$ Battlefield \
         | Execute$ TrigBuf | TriggerDescription$ Whenever a large creature enters, you may put two +1/+1 counters on it.\n\
         SVar:TrigBuf:DB$ PutCounter | Defined$ TriggeredCardLKICopy | CounterType$ P1P1 | CounterNum$ 2",
    );
    assert!(
        prose_single.abilities[0].contains("Effect::MayDo { effects: &[Effect::AddCounterFilter"),
        "{}",
        prose_single.abilities[0]
    );

    // Multi-clause / conditional prose ", you may ... If you do, ..." without `OptionalDecider$` refuses.
    assert!(refused(
        "Name:ProseMulti\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield \
         | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield \
         | Execute$ TrigDraw | TriggerDescription$ Whenever a creature enters, you may discard a card. If you do, draw a card.\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1"
    ));
}

#[test]
fn wave3_effect_api_statics_and_dont_untap() {
    let unblockable = read(
        "Name:ShadowStep\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | StaticAbilities$ NoBlock\n\
         SVar:NoBlock:Mode$ CantBlockBy | ValidAttacker$ Card.IsRemembered | ValidBlocker$ Creature.powerGE3",
    );
    assert!(
        unblockable.abilities[0]
            .contains("Effect::ModifyTargets { modifier: Modifier::CantBeBlockedBy(")
            && unblockable.abilities[0].contains("Duration::UntilEndOfTurn"),
        "{}",
        unblockable.abilities[0]
    );

    let goad_like = read(
        "Name:ForcedFight\nManaCost:1 R\nTypes:Creature\nPT:2/2\n\
         A:AB$ Effect | Cost$ R T | ValidTgts$ Creature | RememberObjects$ Targeted \
         | ForgetOnMoved$ Battlefield | StaticAbilities$ MustAtk\n\
         SVar:MustAtk:Mode$ MustAttack | ValidCreature$ Card.IsRemembered",
    );
    assert!(
        goad_like.abilities[0]
            .contains("Effect::ModifyTargets { modifier: Modifier::AttacksEachCombat"),
        "{}",
        goad_like.abilities[0]
    );

    let no_regen = read(
        "Name:Scythe\nManaCost:1 B\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | StaticAbilities$ NR\n\
         SVar:NR:Mode$ CantRegenerate | ValidCard$ Card.IsRemembered",
    );
    assert!(
        no_regen.abilities[0].contains("Modifier::CantBeRegenerated"),
        "{}",
        no_regen.abilities[0]
    );

    let no_max = read(
        "Name:OpenMind\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ Effect | Duration$ UntilYourNextTurn | StaticAbilities$ Hand\n\
         SVar:Hand:Mode$ Continuous | Affected$ You | NoHandSize$ True",
    );
    assert!(
        no_max.abilities[0].contains(
            "Effect::continuous(&Filter::Any, Modifier::NoMaxHandSize, Duration::UntilYourNextTurn)"
        ),
        "{}",
        no_max.abilities[0]
    );

    let lock = read(
        "Name:FrostPin\nManaCost:2 U\nTypes:Creature\nPT:1/3\n\
         A:AB$ Effect | Cost$ T | ValidTgts$ Creature | RememberObjects$ Targeted \
         | Duration$ UntilUntaps | ReplacementEffects$ DontUntap\n\
         SVar:DontUntap:Event$ Untap | ValidCard$ Card.IsRemembered | ValidStepTurnToController$ You | Layer$ CantHappen",
    );
    assert!(
        lock.abilities[0].contains("Modifier::DoesNotUntap")
            && lock.abilities[0]
                .contains("Duration::WhileSourceTapped { control: false, power_limited: false }"),
        "{}",
        lock.abilities[0]
    );

    let freeze_self = read(
        "Name:Overexert\nManaCost:2 R\nTypes:Creature\nPT:3/3\n\
         A:AB$ Effect | Cost$ T | RememberObjects$ Self | Duration$ UntilTheEndOfYourNextUntap \
         | ReplacementEffects$ DontUntap\n\
         SVar:DontUntap:Event$ Untap | ValidCard$ Card.IsRemembered | ValidStepTurnToController$ Player.Activator | Layer$ CantHappen",
    );
    assert!(
        freeze_self.abilities[0].contains("Effect::ModifySource { modifier: Modifier::DoesNotUntap, duration: Duration::UntilYourNextUntapStep }"),
        "{}",
        freeze_self.abilities[0]
    );
}

#[test]
fn wave3_must_block_exile_until_and_trigger_prices() {
    let lure = read(
        "Name:LureBeast\nManaCost:3 G\nTypes:Creature\nPT:4/4\n\
         A:AB$ MustBlock | Cost$ 1 G | ValidTgts$ Creature | Duration$ UntilEndOfCombat",
    );
    assert!(
        lure.abilities[0].contains("Effect::MustBlockSourceIfAbleThisCombat"),
        "{}",
        lure.abilities[0]
    );

    let banisher = read(
        "Name:CageSpirit\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigExile\n\
         SVar:TrigExile:DB$ ChangeZone | ValidTgts$ Creature.OppCtrl | Origin$ Battlefield | Destination$ Exile | Duration$ UntilHostLeavesPlay",
    );
    assert!(
        banisher.abilities[0].contains("Effect::exile_until(")
            && banisher.abilities[0].contains("ExileUntil::SourceLeavesBattlefield"),
        "{}",
        banisher.abilities[0]
    );
    // Multi-target `UntilHostLeavesPlay` stays refused (`ExileLinked` stores one target).
    assert!(refused(
        "Name:BadCage\nManaCost:4 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigExile\n\
         SVar:TrigExile:DB$ ChangeZone | ValidTgts$ Creature.OppCtrl | TargetMin$ 2 | TargetMax$ 2 \
         | Origin$ Battlefield | Destination$ Exile | Duration$ UntilHostLeavesPlay"
    ));

    // Trigger-executed `AB$` with single object cost or `Sac<1/CARDNAME>` lowers to `PlayerMayPayCostThen`.
    let sac_trig = read(
        "Name:AltarSprite\nManaCost:1 B\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | OptionalDecider$ You | Execute$ TrigSac\n\
         SVar:TrigSac:AB$ Draw | Cost$ Sac<1/CARDNAME/this creature> | NumCards$ 2",
    );
    assert!(
        sac_trig.abilities[0].contains("Effect::PlayerMayPayCostThen")
            && sac_trig.abilities[0].contains("CostPart::Sacrifice(&Filter::This)"),
        "{}",
        sac_trig.abilities[0]
    );
    // Trailing mana after `Sac<1/CARDNAME/...>` is part of the price.
    let sac_and_mana = read(
        "Name:SacManaTrig\nManaCost:1 B\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield \
         | OptionalDecider$ You | Execute$ TrigSac\n\
         SVar:TrigSac:AB$ Draw | Cost$ Sac<1/CARDNAME/this creature> 2 | NumCards$ 2",
    );
    assert!(
        sac_and_mana.abilities[0]
            .contains("cost: cost!(\"{2}\"), paid: &[Effect::SacrificeSelf, Effect::draw(2)]"),
        "{}",
        sac_and_mana.abilities[0]
    );

    // Switched `UnlessCost$` with `PayLife` and `UnlessResolveSubs$ WhenPaid`.
    let life_unless = read(
        "Name:BloodChoice\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 1 | UnlessCost$ PayLife<2> | UnlessPayer$ You | UnlessSwitched$ True \
         | UnlessResolveSubs$ WhenPaid | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | LifeAmount$ 1",
    );
    assert!(
        life_unless.abilities[0].contains("Effect::PlayerMayPayLifeThen"),
        "{}",
        life_unless.abilities[0]
    );
}

#[test]
fn wave3_mana_amounts_costs_and_activation_svar_checks() {
    let minus_amt = read(
        "Name:HandDiff\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ X\n\
         SVar:X:Number$7/Minus.Y\n\
         SVar:Y:Count$CardsInYourHand",
    );
    assert!(
        minus_amt.abilities[0].contains(
            "Amount::ConstantMinus { constant: 7, subtract: &Amount::HandSize(PlayerRel::You) }"
        ),
        "{}",
        minus_amt.abilities[0]
    );

    let colors_amt = read(
        "Name:PrismGain\nManaCost:1 W\nTypes:Sorcery\n\
         A:SP$ GainLife | LifeAmount$ X\n\
         SVar:X:Count$Valid Creature.YouCtrl$Colors",
    );
    assert!(
        colors_amt.abilities[0].contains("Amount::DistinctColorsAmong("),
        "{}",
        colors_amt.abilities[0]
    );

    let energy_act = read(
        "Name:SparkCell\nManaCost:2\nTypes:Artifact\n\
         A:AB$ Draw | Cost$ PayEnergy<2> T | NumCards$ 1 | CheckSVar$ X | SVarCompare$ GE2\n\
         SVar:X:Count$YourEnergyCounters",
    );
    assert!(
        energy_act.abilities[0].contains("PayEnergy(2)")
            && energy_act.abilities[0].contains("Amount::CountersOnYou(CounterKind::Energy)"),
        "{}",
        energy_act.abilities[0]
    );

    let top_exile_spell = read(
        "Name:DeckBurn\nManaCost:R\nTypes:Instant\n\
         A:SP$ DealDamage | Cost$ R ExileFromTop<2/Card> | ValidTgts$ Any | NumDmg$ 3",
    );
    assert_eq!(
        top_exile_spell.mandatory_additional_costs,
        ["CostPart::ExileTopOfLibrary(2)"]
    );

    let draw_both = read(
        "Name:SharedPage\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ Draw | ValidTgts$ Player | Defined$ TargetedAndYou | NumCards$ 1",
    );
    assert!(
        draw_both.abilities[0].contains("Effect::draw(1)")
            && draw_both.abilities[0].contains(
                "Effect::DrawCardsFor { amount: Amount::Fixed(1), who: PlayerRel::Chosen }"
            ),
        "{}",
        draw_both.abilities[0]
    );

    let dmg_enchanted = read(
        "Name:BurnAura\nManaCost:1 R\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigHit\n\
         SVar:TrigHit:DB$ DealDamage | Defined$ Enchanted | NumDmg$ 1",
    );
    let joined = dmg_enchanted.abilities.join("\n");
    assert!(joined.contains("Effect::DealDamageToAttached"), "{joined}");
}

#[test]
fn wave4_wired_spell_costs_and_prevention_helpers() {
    // Wired `kicker::parse_spell_cost_parts` unlocks `Sac<X/...>` and `Discard<2/...>` on spells.
    let sac_x = read(
        "Name:SacXSpell\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Draw | Cost$ 1 B Sac<X/Creature> | NumCards$ X\n\
         SVar:X:Count$xPaid",
    );
    assert!(
        sac_x
            .mandatory_additional_costs
            .iter()
            .any(|c| c.contains("CostPart::SacrificeX(")),
        "{:?}",
        sac_x.mandatory_additional_costs
    );

    // Wired `prevention::prevention_effect_shield` unlocks standalone `Effect | ReplacementEffects$` shields.
    let carpet = read(
        "Name:SkyCarpet\nManaCost:5\nTypes:Artifact\n\
         A:AB$ Effect | Cost$ 5 T | ReplacementEffects$ RPrevent\n\
         SVar:RPrevent:Event$ DamageDone | Prevent$ True | ActiveZones$ Command | ValidTarget$ You | ValidSource$ Creature.attacking",
    );
    assert!(
        carpet.abilities[0].contains("Effect::PreventAllDamageFromMatchingThisTurn"),
        "{}",
        carpet.abilities[0]
    );

    // Wired `prevention::prevent_from_chosen_source_chained` unlocks targeted `ChooseSource -> DB$ Effect`.
    let warder = read(
        "Name:TargetedShield\nManaCost:1 W\nTypes:Creature\nPT:1/1\n\
         A:AB$ ChooseSource | Cost$ W T | Choices$ Card,Emblem | SubAbility$ DBShield\n\
         SVar:DBShield:DB$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | ForgetOnMoved$ Battlefield \
         | ReplacementEffects$ RPrev | ConditionDefined$ ChosenCard | ConditionPresent$ Card,Emblem | SubAbility$ DBCleanup\n\
         SVar:RPrev:Event$ DamageDone | ActiveZones$ Command | ValidSource$ Card.ChosenCardStrict,Emblem.ChosenCard | ValidTarget$ Card.IsRemembered | PreventionEffect$ True | ReplaceWith$ DBExile\n\
         SVar:DBExile:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile\n\
         SVar:DBCleanup:DB$ Cleanup | ClearChosenCard$ True",
    );
    assert!(
        warder.abilities[0].contains("Effect::PreventFromChosenSource")
            && warder.abilities[0].contains("target = Some(TargetSpec::Object(&Filter::CREATURE))"),
        "{}",
        warder.abilities[0]
    );
}

#[test]
fn wave4_triggers_secondary_controlled_blocked_and_multi_sac_price() {
    // Hoisted `Secondary$ True` works on `Attacks` / `ChangesZone` triggers.
    let dual = read(
        "Name:DualTitan\nManaCost:4 R\nTypes:Creature\nPT:4/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigDraw\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Secondary$ True | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(dual.abilities.len(), 2, "{:?}", dual.abilities);

    // `AttackerBlocked` on non-self lowers to `Trigger::ControlledBecomesBlocked`.
    let team_blk = read(
        "Name:PhalanxLeader\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ AttackerBlocked | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | Defined$ TriggeredAttackerLKICopy | NumAtt$ +1 | NumDef$ +1",
    );
    assert!(
        team_blk.abilities[0].contains("Trigger::ControlledBecomesBlocked(")
            && team_blk.abilities[0].contains("Effect::PumpEventObject"),
        "{}",
        team_blk.abilities[0]
    );

    // Multi-sacrifice trigger price lowers to `Effect::PlayerMaySacrificeNThen`.
    let altar = read(
        "Name:TwinAltar\nManaCost:3 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | OptionalDecider$ You | Execute$ TrigSac\n\
         SVar:TrigSac:AB$ Draw | Cost$ Sac<2/Creature.YouCtrl> | NumCards$ 2",
    );
    assert!(
        altar.abilities[0].contains("Effect::PlayerMaySacrificeNThen")
            && altar.abilities[0].contains("count: 2"),
        "{}",
        altar.abilities[0]
    );

    // `AttackerBlockedByCreature` paired damage to blocker/attacker + controller + `DamageResolve`.
    let hound = read(
        "Name:BlockHound\nManaCost:2 R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ AttackerBlockedByCreature | ValidCard$ Creature | ValidBlocker$ Card.Self | Execute$ TrigAtk\n\
         T:Mode$ AttackerBlockedByCreature | ValidCard$ Card.Self | ValidBlocker$ Creature | Secondary$ True | Execute$ TrigBlk\n\
         SVar:TrigAtk:DB$ DealDamage | Defined$ TriggeredAttackerLKICopy | NumDmg$ 2 | DamageMap$ True | SubAbility$ DBAtkCtrl\n\
         SVar:TrigBlk:DB$ DealDamage | Defined$ TriggeredBlockerLKICopy | NumDmg$ 2 | DamageMap$ True | SubAbility$ DBBlkCtrl\n\
         SVar:DBAtkCtrl:DB$ DealDamage | Defined$ TriggeredAttackerController | NumDmg$ 2 | SubAbility$ DBRes\n\
         SVar:DBBlkCtrl:DB$ DealDamage | Defined$ TriggeredBlockerController | NumDmg$ 2 | SubAbility$ DBRes\n\
         SVar:DBRes:DB$ DamageResolve",
    );
    assert_eq!(hound.abilities.len(), 1, "{:?}", hound.abilities);
    assert!(
        hound.abilities[0].contains("Trigger::BlocksOrBecomesBlockedBy(&Filter::CREATURE)")
            && hound.abilities[0].contains("TargetSpec::EventObject")
            && hound.abilities[0].contains("PlayerRel::ControllerOfEvent"),
        "{}",
        hound.abilities[0]
    );
}

#[test]
fn wave4_copy_reveal_dig_until_and_hand_graveyard_zones() {
    let copy_spell = read(
        "Name:TwincastFixture\nManaCost:U U\nTypes:Instant\n\
         A:SP$ CopySpellAbility | ValidTgts$ Instant,Sorcery | TargetType$ Spell | MayChooseTarget$ True",
    );
    assert!(
        copy_spell.abilities[0].contains("Effect::CopyTargetSpell { mods: &[] }")
            && copy_spell.abilities[0].contains("TargetSpec::Spell("),
        "{}",
        copy_spell.abilities[0]
    );

    let copy_event = read(
        "Name:CopyEnch\nManaCost:4 R R\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Instant,Sorcery | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigCopy\n\
         SVar:TrigCopy:DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | MayChooseTarget$ True",
    );
    assert!(
        copy_event.abilities[0].contains("Effect::CopyEventSpellOrAbility"),
        "{}",
        copy_event.abilities[0]
    );

    let spy = read(
        "Name:MillSpy\nManaCost:3 B\nTypes:Creature\nPT:2/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigDig\n\
         SVar:TrigDig:DB$ DigUntil | ValidTgts$ Player | IsCurse$ True | Amount$ 1 | Valid$ Land | ValidDescription$ land | RevealedDestination$ Graveyard",
    );
    assert!(
        spy.abilities[0].contains("Effect::RevealUntilMatching { player: PlayerRel::Chosen")
            && spy.abilities[0]
                .contains("matched: SearchDest::Graveyard, otherwise: SearchDest::Graveyard"),
        "{}",
        spy.abilities[0]
    );

    let grave_pick = read(
        "Name:BonesReturn\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | Hidden$ True | Mandatory$ True | ChangeType$ Creature.YouOwn",
    );
    assert!(
        grave_pick.abilities[0].contains("Effect::ChooseFromYourGraveyard")
            && grave_pick.abilities[0]
                .contains("destination: SearchDest::Battlefield, tapped: false, optional: false"),
        "{}",
        grave_pick.abilities[0]
    );

    let hand_top = read(
        "Name:TopPut\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Hand | Destination$ Library | LibraryPosition$ 0 | Mandatory$ True | ChangeNum$ 2",
    );
    assert!(
        hand_top.abilities[0].contains("Effect::PutFromHandOnTop { count: 2 }"),
        "{}",
        hand_top.abilities[0]
    );

    let reveal = read(
        "Name:PeekHand\nManaCost:U\nTypes:Sorcery\n\
         A:SP$ RevealHand | ValidTgts$ Opponent\n\
         Oracle:Target opponent reveals their hand.",
    );
    assert!(
        reveal.abilities[0].contains("Effect::RevealHand { who: PlayerRel::Chosen }"),
        "{}",
        reveal.abilities[0]
    );
}

#[test]
fn wave4_svar_conditions_damage_pump_and_second_destroy() {
    // Active-player upkeep hand check (`TriggeredPlayer$CardsInHand` + `EQ0`) and `Count$Raid`.
    let asylum = read(
        "Name:EmptyHandWatcher\nManaCost:1 B\nTypes:Creature\nPT:3/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | TriggerZones$ Battlefield | CheckSVar$ H | SVarCompare$ EQ0 | Execute$ TrigDraw\n\
         SVar:H:TriggeredPlayer$CardsInHand\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        asylum.abilities[0].contains("Condition::Not(&CHECK1)")
            && asylum
                .statics
                .contains("Amount::HandSize(PlayerRel::ActivePlayer)"),
        "{}\n{}",
        asylum.statics,
        asylum.abilities[0]
    );

    let raid = read(
        "Name:RaidScout\nManaCost:2 R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ R | SVarCompare$ GE1 | Execute$ TrigDraw\n\
         SVar:R:Count$Raid.1.0\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        raid.abilities[0].contains("Condition::AttackedWithAtLeast(1)"),
        "{}",
        raid.abilities[0]
    );

    // `ParentTargeted$CardPower` with `Defined$ TargetedController`, `Pump` hexproof & `Wither`.
    let burn_ctrl = read(
        "Name:SearingHit\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ Destroy | ValidTgts$ Creature | SubAbility$ DBBurn\n\
         SVar:DBBurn:DB$ DealDamage | Defined$ TargetedController | NumDmg$ X\n\
         SVar:X:ParentTargeted$CardPower",
    );
    assert!(
        burn_ctrl.abilities[0].contains(
            "Effect::DealDamage { amount: Amount::TargetPower, target: TargetSpec::Player(PlayerRel::ControllerOfTarget) }"
        ),
        "{}",
        burn_ctrl.abilities[0]
    );

    let calm = read(
        "Name:CalmShield\nManaCost:W\nTypes:Instant\n\
         A:SP$ Pump | Defined$ You | KW$ Hexproof | Duration$ UntilYourNextTurn",
    );
    assert!(
        calm.abilities[0].contains(
            "Effect::continuous(&Filter::Any, Modifier::PlayerHexproof { who: PlayerRel::You }, Duration::UntilYourNextTurn)"
        ),
        "{}",
        calm.abilities[0]
    );

    let deathtouch_pump = read(
        "Name:BlightBlade\nManaCost:1 B\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | KW$ Deathtouch | Duration$ UntilEndOfCombat",
    );
    assert!(
        deathtouch_pump.abilities[0].contains("KeywordSet::DEATHTOUCH")
            && deathtouch_pump.abilities[0].contains("Duration::UntilEndOfCombat"),
        "{}",
        deathtouch_pump.abilities[0]
    );
    for (kw, expected) in [
        ("Wither", "KeywordSet::WITHER"),
        ("Horsemanship", "KeywordSet::HORSEMANSHIP"),
        ("Skulk", "KeywordSet::SKULK"),
        ("Enlist", "KeywordSet::ENLIST"),
        ("Read ahead", "KeywordSet::READ_AHEAD"),
    ] {
        let pumped = read(&format!(
            "Name:GateTest\nManaCost:1 B\nTypes:Instant\n\
             A:SP$ Pump | ValidTgts$ Creature | KW$ {kw} | Duration$ UntilEndOfCombat"
        ));
        assert!(
            pumped.abilities[0].contains(expected)
                && pumped.abilities[0].contains("Duration::UntilEndOfCombat"),
            "{}",
            pumped.abilities[0]
        );
    }

    // Second-target `Destroy` emits `DestroyTargetSlots { targets: &[TargetSlot::Second], .. }`.
    let twin_kill = read(
        "Name:DoubleBreak\nManaCost:3 W B\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Artifact | SubAbility$ DBKill2\n\
         SVar:DBKill2:DB$ Destroy | ValidTgts$ Enchantment | NoRegen$ True",
    );
    assert!(
        twin_kill.abilities[0].contains(
            "Effect::DestroyTargetSlots { targets: &[TargetSlot::Second], no_regen: true }"
        ),
        "{}",
        twin_kill.abilities[0]
    );
}

#[test]
fn wave5_blocked_attacker_and_graveyard_may_play() {
    let blocked_pack = read(
        "Name:PackAlpha\nManaCost:1 R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ AttackerBlocked | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | Defined$ TriggeredAttacker | NumAtt$ +X | NumDef$ +X\n\
         SVar:X:Count$Valid Creature.blockingTriggeredAttacker",
    );
    assert!(
        blocked_pack.statics.contains("Filter::BlockingReference")
            && !blocked_pack.statics.contains("Filter::BlockingSource"),
        "{}",
        blocked_pack.statics
    );

    let crucible = read(
        "Name:LoamVessel\nManaCost:3\nTypes:Artifact\n\
         S:Mode$ Continuous | Affected$ Land.YouOwn | AffectedZone$ Graveyard | MayPlay$ True",
    );
    assert_eq!(
        crucible.abilities,
        ["static_ability!(Filter::Any, Modifier::PlayLandsFromGraveyard)"]
    );
    let seasonal_loam = read(
        "Name:TurnVessel\nManaCost:2 G\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Land.YouOwn | AffectedZone$ Graveyard | Condition$ PlayerTurn | MayPlay$ True",
    );
    assert_eq!(
        seasonal_loam.abilities,
        [
            "static_ability!(Filter::Any, Modifier::PlayLandsFromGraveyard, condition = Some(Condition::YourTurn))"
        ]
    );
    assert!(refused(
        "Name:BadLoam\nManaCost:3\nTypes:Artifact\n\
         S:Mode$ Continuous | Affected$ Land.YouOwn | AffectedZone$ Graveyard | MayPlay$ True | MayPlayLimit$ 1"
    ));
    let all_grave = read(
        "Name:GraveHall\nManaCost:3 B B\nTypes:Enchantment\n\
         S:Mode$ Continuous | Affected$ Card.YouCtrl | AffectedZone$ Graveyard | MayPlay$ True",
    );
    assert_eq!(
        all_grave.abilities,
        [
            "static_ability!(Filter::Any, Modifier::PlayLandsFromGraveyard)",
            "static_ability!(Filter::Any, Modifier::CastSpellsFromGraveyard)",
        ]
    );
    assert!(refused(
        "Name:SubtypeGrave\nManaCost:2 B\nTypes:Creature\nPT:3/3\n\
         S:Mode$ Continuous | Affected$ Knight.YouCtrl | AffectedZone$ Graveyard | MayPlay$ True"
    ));

    let kess = read(
        "Name:ArcaneEcho\nManaCost:1 U B R\nTypes:Creature\nPT:3/4\n\
         S:Mode$ Continuous | Affected$ Instant.YouCtrl,Sorcery.YouCtrl | Condition$ PlayerTurn | ReplaceGraveyard$ Exile | MayPlay$ True | MayPlayLimit$ 1 | EffectZone$ Battlefield | AffectedZone$ Graveyard",
    );
    assert_eq!(
        kess.abilities,
        ["static_ability!(Filter::Any, Modifier::GraveyardInstantSorceryOnce)"]
    );
    assert!(refused(
        "Name:BadKess\nManaCost:1 U B R\nTypes:Creature\nPT:3/4\n\
         S:Mode$ Continuous | Affected$ Instant.YouCtrl,Sorcery.YouCtrl | Condition$ PlayerTurn | MayPlay$ True | MayPlayLimit$ 1 | AffectedZone$ Graveyard"
    ));
}

#[test]
fn wave5_reduce_cost_and_spell_prevention() {
    let smith = read(
        "Name:SteelSmith\nManaCost:1 W\nTypes:Creature\nPT:1/1\n\
         S:Mode$ ReduceCost | ValidCard$ Card | ValidSpell$ Activated.Equip | Activator$ You | Amount$ 1",
    );
    assert_eq!(
        smith.abilities,
        ["static_ability!(Filter::ControlledByYou, Modifier::EquipCostsLess(1))"]
    );
    assert!(refused(
        "Name:BadSmith\nManaCost:1 W\nTypes:Creature\nPT:1/1\n\
         S:Mode$ ReduceCost | ValidCard$ Card | ValidSpell$ Activated.Equip | Activator$ You | Amount$ 1 | MinMana$ 1"
    ));
    let target_smith = read(
        "Name:TargetSmith\nManaCost:R\nTypes:Creature\nPT:1/1\n\
         S:Mode$ ReduceCost | ValidTarget$ Card.Self | ValidSpell$ Activated.Equip | Activator$ You | Amount$ 3",
    );
    assert!(target_smith.abilities[0].contains("Modifier::EquipCostsLessIfTargets"));

    let grounds = read(
        "Name:TrainingRing\nManaCost:U\nTypes:Enchantment\n\
         S:Mode$ ReduceCost | ValidCard$ Creature.YouCtrl | Type$ Ability | Amount$ 2 | MinMana$ 1 | AffectedZone$ Battlefield",
    );
    assert_eq!(
        grounds.abilities,
        [
            "static_ability!(Filter::YOUR_CREATURE, Modifier::AbilitiesCostLess { amount: 2, minimum: 1 })"
        ]
    );
    assert!(refused(
        "Name:ZirdaLike\nManaCost:1 R W\nTypes:Creature\nPT:3/3\n\
         S:Mode$ ReduceCost | ValidCard$ Card | Activator$ You | ValidSpell$ Activated.!ManaAbility | Amount$ 2 | MinMana$ 1"
    ));
    assert!(refused(
        "Name:AnyZoneAbil\nManaCost:2\nTypes:Artifact\n\
         S:Mode$ ReduceCost | ValidCard$ Card | Activator$ You | Type$ Ability | Amount$ 1"
    ));

    let gy_reduce = read(
        "Name:GraveDiscount\nManaCost:3 U\nTypes:Instant\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | EffectZone$ All | Amount$ 2 | CheckSVar$ GY | SVarCompare$ GE3\n\
         SVar:GY:Count$ValidGraveyard Instant,Sorcery\n\
         A:SP$ Draw | NumCards$ 2",
    );
    assert!(
        gy_reduce.abilities[0].contains("Condition::AmountAtLeast(Amount::CountOf")
            && gy_reduce.abilities[0].contains("ZoneSel::GraveyardAll")
            && gy_reduce.abilities[0].contains(", 3)"),
        "{}",
        gy_reduce.abilities[0]
    );
    let opp_gy_reduce = read(
        "Name:StoryDiscount\nManaCost:4 U U U\nTypes:Instant\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | EffectZone$ All | Amount$ 3 | CheckSVar$ X | SVarCompare$ GE7\n\
         SVar:X:PlayerCountOpponents$HighestCardsInGraveyard\n\
         A:SP$ Draw | NumCards$ 4",
    );
    assert_eq!(
        opp_gy_reduce.abilities[0],
        "static_ability!(Filter::This, Modifier::SpellsCostLess(3), zone = ZoneRef::Stack, condition = Some(Condition::OpponentGraveyardCountAtLeast(7)))"
    );

    let spell_ward = read(
        "Name:SpellVeil\nManaCost:1 R W\nTypes:Creature\nPT:2/3\n\
         R:Event$ DamageDone | ActiveZones$ Battlefield | ValidSource$ Spell | ValidTarget$ You,Permanent.YouCtrl | Prevent$ True",
    );
    assert!(
        spell_ward
            .statics
            .contains("Filter::InZone(ZoneRef::Stack)")
            && spell_ward.abilities.len() == 2
            && spell_ward.abilities[0].contains("Modifier::PreventDamageToYouFrom(&SOURCE1)")
            && spell_ward.abilities[1].contains("Modifier::PreventDamageFrom(&SOURCE1)"),
        "{}\n{:?}",
        spell_ward.statics,
        spell_ward.abilities
    );
    assert!(refused(
        "Name:BadComb\nManaCost:1 W\nTypes:Enchantment\n\
         R:Event$ DamageDone | ActiveZones$ Battlefield | ValidTarget$ You,Permanent.YouCtrl | IsCombat$ True | Prevent$ True"
    ));
    assert!(refused(
        "Name:BadOpp\nManaCost:1 W\nTypes:Enchantment\n\
         R:Event$ DamageDone | ActiveZones$ Battlefield | ValidTarget$ You,Opponent | Prevent$ True"
    ));
}

#[test]
fn wave6_copy_permanent_become_copy_and_copy_spell_ability() {
    let token_copy = read(
        "Name:MirrorSpark\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ CopyPermanent | ValidTgts$ Creature.YouCtrl | NumCopies$ 2 | NonLegendary$ True | SetPower$ 3 | SetToughness$ 3 | SetColor$ Red | SetCreatureTypes$ Goblin | AddKeywords$ Haste | TokenTapped$ True | TokenAttacking$ True | PumpKeywords$ Haste | AtEOT$ Exile",
    );
    let a = &token_copy.abilities[0];
    assert!(a.contains("Effect::CreateTokenCopy"), "{a}");
    assert!(a.contains("amount: Amount::Fixed(2)"), "{a}");
    assert!(
        a.contains("CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)"),
        "{a}"
    );
    assert!(a.contains("CopyMod::SetPT(3, 3)"), "{a}");
    assert!(
        a.contains("CopyMod::SetColor(ColorSet::from_slice(&[Color::Red]))"),
        "{a}"
    );
    assert!(
        a.contains("CopyMod::SetCreatureTypes(&[subtypes::creature::GOBLIN])"),
        "{a}"
    );
    assert!(
        a.contains("CopyMod::AddKeyword(KeywordSet::HASTE)")
            && a.contains("tapped: true, attacking: true, haste_until_eot: false")
            && a.contains("keywords: KeywordSet::HASTE, duration: Duration::Indefinitely"),
        "{a}"
    );
    assert!(
        a.contains("cleanup: CopyCleanup::ExileAtNextEndStep"),
        "{a}"
    );

    let pop =
        read("Name:SeedSong\nManaCost:W\nTypes:Sorcery\nA:SP$ CopyPermanent | Populate$ True");
    assert!(pop.abilities[0].contains("Effect::ChooseAndCreateTokenCopy"));

    let kicked_copy = read(
        "Name:ReplicateWave\nManaCost:2 U U\nTypes:Sorcery\nK:Kicker:5\n\
         A:SP$ CopyPermanent | ValidTgts$ Creature | NumCopies$ X\nSVar:X:Count$Kicked.5.1",
    );
    assert!(
        kicked_copy.abilities[0].contains("Effect::IfKicked")
            && kicked_copy.abilities[0].contains("Amount::Fixed(5)"),
        "{}",
        kicked_copy.abilities[0]
    );

    let clone_gy = read(
        "Name:ShiftLooter\nManaCost:U B\nTypes:Legendary Creature Shapeshifter\nPT:1/3\n\
         A:AB$ Clone | Cost$ 2 | ValidTgts$ Creature.YouOwn | TgtZone$ Graveyard | NewName$ ShiftLooter | AddTypes$ Legendary | GainThisAbility$ True | Duration$ UntilEndOfTurn",
    );
    let a = &clone_gy.abilities[0];
    assert!(a.contains("Effect::BecomeCopy"), "{a}");
    assert!(a.contains("CopyMod::SetName(\"ShiftLooter\")"), "{a}");
    assert!(a.contains("CopyMod::KeepResolvingAbility"), "{a}");
    assert!(a.contains("until_eot: true"), "{a}");

    let dual_clone = read(
        "Name:TwinMask\nManaCost:1 G U\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ 0 | SubAbility$ Make\n\
         SVar:Make:DB$ Clone | CloneTarget$ ParentTarget | ValidTgts$ Creature | TargetUnique$ True | Duration$ UntilEndOfTurn",
    );
    assert!(dual_clone.abilities[0].contains("original_is_second_target: true"));

    let mirror_all = read(
        "Name:WeaveAll\nManaCost:2 U U\nTypes:Instant\n\
         A:SP$ Clone | ValidTgts$ Creature.nonLegendary | CloneTarget$ Valid Creature | Duration$ UntilEndOfTurn",
    );
    assert!(mirror_all.abilities[0].contains("subject_filter: Some(&Filter::CREATURE)"));

    let copy_spell = read(
        "Name:DualFork\nManaCost:U U\nTypes:Instant\n\
         A:SP$ CopySpellAbility | ValidTgts$ Card | TargetType$ Spell,Activated,Triggered | NumCopies$ 2 | NonLegendary$ True",
    );
    let a = &copy_spell.abilities[0];
    assert!(a.contains("Effect::CopySpellOrAbility"), "{a}");
    assert!(a.contains("may_choose_new_targets: false"), "{a}");
    assert!(
        a.contains("CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)"),
        "{a}"
    );

    assert!(refused(
        "Name:BadPow\nTypes:Sorcery\nA:SP$ CopyPermanent | ValidTgts$ Creature | SetPower$ 2"
    ));
}

#[test]
fn wave6_optional_copy_spell_uses_may_do_for_non_controller() {
    let chain_obj = read(
        "Name:ChainShatter\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Artifact | SubAbility$ Copy\n\
         SVar:Copy:DB$ CopySpellAbility | Defined$ Parent | Controller$ TargetedController | Optional$ True | MayChooseTarget$ True",
    );
    assert!(
        chain_obj.abilities[0].contains(
            "Effect::MayDoFor { player: PlayerRel::ControllerOfTarget, effects: &[Effect::CopySpellOrAbility"
        ),
        "{}",
        chain_obj.abilities[0]
    );
    let chain_player = read(
        "Name:ChainDiscard\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Discard | ValidTgts$ Player | NumCards$ 2 | Mode$ TgtChoose | SubAbility$ Copy\n\
         SVar:Copy:DB$ CopySpellAbility | Defined$ Parent | Controller$ TargetedPlayer | Optional$ True | MayChooseTarget$ True",
    );
    assert!(
        chain_player.abilities[0].contains(
            "Effect::MayDoFor { player: PlayerRel::Chosen, effects: &[Effect::CopySpellOrAbility"
        ),
        "{}",
        chain_player.abilities[0]
    );
    assert!(refused(
        "Name:ChainMulti\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 1 | SubAbility$ Copy\n\
         SVar:Copy:DB$ CopySpellAbility | Defined$ Parent | Controller$ Opponent | Optional$ True | MayChooseTarget$ True"
    ));
}

#[test]
fn wave6_flip_coin_roll_dice_and_triggers() {
    let flip = read(
        "Name:CoinBreaker\nManaCost:1 R\nTypes:Creature Goblin\nPT:1/1\n\
         A:AB$ FlipCoin | Cost$ R T | ValidTgts$ Artifact | WinSubAbility$ Win | LoseSubAbility$ Lose\n\
         SVar:Win:DB$ Destroy | Defined$ Targeted\n\
         SVar:Lose:DB$ Sacrifice | Defined$ Self",
    );
    let a = &flip.abilities[0];
    assert!(
        a.contains("Effect::FlipCoin { won: &[Effect::destroy("),
        "{a}"
    );
    assert!(a.contains("lost: &[Effect::SacrificeSelf]"), "{a}");

    let until_lose = read(
        "Name:ChaosEye\nManaCost:4 R\nTypes:Creature Goblin\nPT:3/3\n\
         T:Mode$ FlippedCoin | ValidPlayer$ You | ValidResult$ Win | TriggerZones$ Battlefield | Execute$ Draw\n\
         SVar:Draw:DB$ Draw | Defined$ You | NumCards$ 1\n\
         A:AB$ FlipCoin | Cost$ T | FlipUntilYouLose$ True | RememberNumber$ Wins | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ Wins",
    );
    assert!(
        until_lose.abilities[0]
            .contains("Trigger::CoinFlipped { who: PlayerRel::You, outcome: Some(true) }"),
        "{}",
        until_lose.abilities[0]
    );
    assert!(
        until_lose.abilities[1].contains("Effect::FlipUntilLose")
            && until_lose.abilities[1].contains("Amount::CoinsWonThisResolution"),
        "{}",
        until_lose.abilities[1]
    );

    let d20 = read(
        "Name:DungeonRogue\nManaCost:2 B\nTypes:Creature Goblin\nPT:2/2\n\
         A:AB$ RollDice | Cost$ 2 | Sides$ 20 | ResultSubAbilities$ 1-9:Low,10-19:Mid,20:Crit\n\
         SVar:Low:DB$ GainLife | Defined$ You | LifeAmount$ 1\n\
         SVar:Mid:DB$ GainLife | Defined$ You | LifeAmount$ 2\n\
         SVar:Crit:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    let a = &d20.abilities[0];
    assert!(
        a.contains("Effect::RollDice { count: Amount::Fixed(1), sides: 20, modifier: 0 }"),
        "{a}"
    );
    assert!(
        a.contains("Effect::IfDieRollInRange { min: 1, max: 9"),
        "{a}"
    );
    assert!(a.contains("min: 20, max: 20"), "{a}");

    let roll_val = read(
        "Name:DiceSquirrel\nManaCost:1 G\nTypes:Creature Goblin\nPT:1/1\n\
         A:AB$ RollDice | Cost$ T | ResultSVar$ Result | SubAbility$ Pump\n\
         SVar:Pump:DB$ Pump | Defined$ Self | NumAtt$ +X\n\
         SVar:X:SVar$Result/Minus.1\n\
         T:Mode$ RolledDie | ValidPlayer$ You | ValidResult$ GE4 | TriggerZones$ Battlefield | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ R\n\
         SVar:R:TriggerCount$Result",
    );
    assert!(
        roll_val.abilities[0]
            .contains("Amount::SaturatingSub { base: &Amount::LastDieRoll, subtract: 1 }"),
        "{}",
        roll_val.abilities[0]
    );
    assert!(
        roll_val.abilities[1]
            .contains("Trigger::DieRolled { who: PlayerRel::You, min_result: Some(4) }")
            && roll_val.abilities[1].contains("Amount::EventAmount"),
        "{}",
        roll_val.abilities[1]
    );

    assert!(refused(
        "Name:NoCallFlip\nTypes:Instant\nA:SP$ FlipCoin | NoCall$ True | HeadsSubAbility$ D\nSVar:D:DB$ Draw | NumCards$ 1"
    ));
    assert!(refused(
        "Name:ExactRoll\nTypes:Creature\nPT:1/1\nT:Mode$ RolledDie | ValidPlayer$ You | ValidResult$ EQ6 | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1"
    ));
}

#[test]
fn wave6_phasing_dual_target_tap_slots_and_event_toughness() {
    let familiar = read(
        "Name:PhaseImp\nManaCost:1 U\nTypes:Creature Goblin\nPT:2/2\n\
         T:Mode$ PhaseOut | ValidCard$ Card.phasedOutSelf | Execute$ Mill\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | TriggerZones$ Battlefield | Secondary$ True | Execute$ Mill\n\
         SVar:Mill:DB$ Mill | NumCards$ 3\n\
         T:Mode$ PhaseIn | ValidCard$ Card.Self | Execute$ Draw\n\
         SVar:Draw:DB$ Draw | Defined$ You | NumCards$ 1\n\
         A:AB$ Effect | Cost$ U | RememberObjects$ Self | ForgetOnMoved$ Battlefield | StaticAbilities$ Lock | Duration$ UntilYourNextUpkeep\n\
         SVar:Lock:Mode$ CantPhaseOut | ValidCard$ Card.IsRemembered",
    );
    assert!(
        familiar.abilities[0].contains("Trigger::PhasesOutOrLeavesBattlefield(&Filter::This)"),
        "{:?}",
        familiar.abilities
    );
    assert!(familiar.abilities[1].contains("Trigger::PHASES_IN"));
    assert!(
        familiar.abilities[2].contains("Modifier::CantPhaseOut")
            && familiar.abilities[2].contains("Duration::UntilYourNextUpkeep"),
        "{}",
        familiar.abilities[2]
    );

    let oubliette = read(
        "Name:PhasePrison\nManaCost:1 B B\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Out\n\
         SVar:Out:DB$ Phases | ValidTgts$ Creature | WontPhaseInNormal$ True | ConditionPresent$ Card.Self | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | Triggers$ Back | RememberObjects$ Targeted | ImprintCards$ Self | ConditionPresent$ Card.Self | Duration$ Permanent | ForgetOnPhasedIn$ True\n\
         SVar:Back:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.IsImprinted | Execute$ In | TriggerZones$ Command | TriggerController$ TriggeredCardController | Static$ True\n\
         SVar:In:DB$ Phases | Defined$ Remembered | Tapped$ True | PhaseInOrOut$ True | SubAbility$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Command | Destination$ Exile | Defined$ Self",
    );
    assert!(
        oubliette.abilities[0]
            .contains("Effect::PhaseOutUntilSourceLeaves { tap_on_phase_in: true }"),
        "{}",
        oubliette.abilities[0]
    );

    let conceal = read(
        "Name:HideAll\nManaCost:2 W W\nTypes:Instant\n\
         A:SP$ Phases | ValidTgts$ Permanent.nonLand+YouCtrl | TargetMin$ 0 | TargetMax$ MaxTgts\n\
         SVar:MaxTgts:Count$Valid Permanent.nonLand+YouCtrl",
    );
    assert!(
        conceal.abilities[0].contains("Effect::PhaseOut { target: Some(")
            && conceal.abilities[0].contains("TargetReq::up_to(")
            && conceal.abilities[0].contains(", 255)"),
        "{}",
        conceal.abilities[0]
    );

    let dual_tap = read(
        "Name:DualTap\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Tap | ValidTgts$ Creature | SubAbility$ UntapSecond\n\
         SVar:UntapSecond:DB$ Untap | ValidTgts$ Creature | TargetUnique$ True",
    );
    let a = &dual_tap.abilities[0];
    assert!(
        a.contains("Effect::TapTargetSlot(TargetSlot::First)"),
        "{a}"
    );
    assert!(
        a.contains("Effect::UntapTargetSlot(TargetSlot::Second)"),
        "{a}"
    );

    let deadshot_like = read(
        "Name:TapBite\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ Tap | ValidTgts$ Creature | SubAbility$ Hit\n\
         SVar:Hit:DB$ DealDamage | ValidTgts$ Creature | DamageSource$ ParentTarget | NumDmg$ X | TargetUnique$ True\n\
         SVar:X:ParentTargeted$CardPower",
    );
    assert!(
        deadshot_like.abilities[0].contains("Effect::TapTargetSlot(TargetSlot::First)"),
        "{}",
        deadshot_like.abilities[0]
    );

    let chorus = read(
        "Name:ToughChorus\nManaCost:3 W W\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ X\n\
         SVar:X:TriggeredCardLKICopy$Toughness",
    );
    assert!(
        chorus.abilities[0].contains("Amount::EventLastToughness"),
        "{}",
        chorus.abilities[0]
    );
}

#[test]
fn wave7_amass_and_prepare_rules() {
    let mut tok_cats = cats();
    for sub in ["Orc", "Zombie", "Army"] {
        tok_cats.creature.push(sub.to_string());
    }
    tok_cats.normalize();
    let army_tokens = TokenLookup::held(&[
        (
            "b_0_0_orc_army",
            "Name:Orc Army Token\nColors:black\nTypes:Creature Orc Army\nPT:0/0",
        ),
        (
            "b_0_0_zombie_army",
            "Name:Zombie Army Token\nColors:black\nTypes:Creature Zombie Army\nPT:0/0",
        ),
    ]);
    let amass_orc = transcode(
        &parse("Name:OrcRally\nManaCost:1 B\nTypes:Sorcery\nA:SP$ Amass | Type$ Orc | Num$ 2"),
        &tok_cats,
        Some(&army_tokens),
    )
    .expect("amass Orcs 2");
    assert!(
        amass_orc.abilities[0].contains(
            "Effect::Amass { token: &generated_tokens::ORC_ARMY_0_0_BLACK, \
             subtype: subtypes::creature::ORC, amount: Amount::Fixed(2) }"
        ),
        "{}",
        amass_orc.abilities[0]
    );
    assert!(
        transcode(
            &parse(
                "Name:RememberAmass\nManaCost:2 B\nTypes:Sorcery\n\
                 A:SP$ Amass | Type$ Zombie | Num$ 2 | RememberAmass$ True"
            ),
            &tok_cats,
            Some(&army_tokens),
        )
        .is_none()
    );
    assert!(
        transcode(
            &parse(
                "Name:OppAmass\nManaCost:1 B\nTypes:Sorcery\n\
                 A:SP$ Amass | Defined$ Opponent | Type$ Zombie | Num$ 1"
            ),
            &tok_cats,
            Some(&army_tokens),
        )
        .is_none()
    );

    let prep_self = read(
        "Name:ReadyMage\nTypes:Creature\nPT:2/2\n\
         A:AB$ AlterAttribute | Cost$ 1 T | Attributes$ Prepared",
    );
    assert!(prep_self.abilities[0].contains("Effect::BecomePrepared"));
    let prep_tgt = read(
        "Name:ReadyTutor\nTypes:Creature\nPT:2/2\n\
         A:AB$ AlterAttribute | Cost$ 2 T | ValidTgts$ Creature | Attributes$ Prepared",
    );
    assert!(prep_tgt.abilities[0].contains("Effect::BecomeTargetPrepared"));
    let saddle_self = read(
        "Name:Steed\nTypes:Creature\nPT:3/3\n\
         A:AB$ AlterAttribute | Cost$ 2 | Defined$ Self | Attributes$ Saddled",
    );
    assert!(saddle_self.abilities[0].contains("Effect::BecomeSaddled"));
    let unprepare = read(
        "Name:Unprepare\nTypes:Creature\nPT:2/2\n\
         A:AB$ AlterAttribute | Cost$ 1 | Attributes$ Prepared | Activate$ False",
    );
    assert!(
        unprepare.abilities[0]
            .contains("Effect::BecomeUnprepared { target: TargetSpec::ThisObject }")
    );
    let suspector = read(
        "Name:Suspector\nTypes:Creature\nPT:2/2\n\
         A:AB$ AlterAttribute | Cost$ 1 | ValidTgts$ Creature | Attributes$ Suspected",
    );
    assert!(suspector.abilities[0].contains("Effect::Suspect { target: TargetSpec::Object("));
    let solver = read(
        "Name:Solver\nTypes:Enchantment\n\
         A:AB$ AlterAttribute | Cost$ 1 | Attributes$ Solved",
    );
    assert!(solver.abilities[0].contains("Effect::SolveSource"));
}

#[test]
fn wave7_monarch_and_unless_rules() {
    let crown_you = read(
        "Name:CrownBearer\nManaCost:3 W\nTypes:Sorcery\n\
         A:SP$ BecomeMonarch | Defined$ You",
    );
    assert!(crown_you.abilities[0].contains("Effect::BecomeMonarch(PlayerRel::You)"));
    let crown_tgt = read(
        "Name:CrownGift\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ BecomeMonarch | ValidTgts$ Player",
    );
    assert!(crown_tgt.abilities[0].contains("Effect::BecomeMonarch(PlayerRel::Chosen)"));
    assert!(refused(
        "Name:BadCrown\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ BecomeMonarch | Defined$ Player"
    ));

    let any_colored = read(
        "Name:TaxSpell\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Draw | Defined$ You | NumCards$ 2 | UnlessCost$ 1 U | UnlessPayer$ Player",
    );
    assert!(
        any_colored.abilities[0].contains(
            "Effect::AnyPlayerMayPayManaOr { cost: mana!(\"{1}{U}\"), effects: &[Effect::draw(2)] }"
        ),
        "{}",
        any_colored.abilities[0]
    );
    let draw_loot = read(
        "Name:DrawUnless\nManaCost:U\nTypes:Instant\n\
         A:SP$ Discard | Defined$ You | Mode$ TgtChoose | NumCards$ 1 | UnlessCost$ Draw<1/You> | UnlessPayer$ You | UnlessSwitched$ True",
    );
    assert!(
        draw_loot.abilities[0].contains(
            "Effect::MayDo { effects: &[Effect::draw(1), Effect::DiscardForPlayers { who: PlayerRel::You, count: 1 }] }"
        ),
        "{}",
        draw_loot.abilities[0]
    );
}

#[test]
fn wave7_alt_cost_conditions_and_self_spell_cast_triggers() {
    for (cond_word, expected) in [
        ("Surge", "Condition::Surge"),
        ("Prowl", "Condition::Prowl"),
        ("Blitz", "Condition::BlitzCostPaid"),
        ("AltCost", "Condition::AltCostPaid"),
    ] {
        let body = read(&format!(
            "Name:AltCheck\nManaCost:2 U\nTypes:Sorcery\n\
             A:SP$ Draw | Defined$ You | NumCards$ 1 | Condition$ {cond_word}"
        ));
        assert!(
            body.abilities[0].contains(expected),
            "{cond_word} -> {}",
            body.abilities[0]
        );
    }

    let branch = read(
        "Name:AltBranch\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ Branch | BranchConditionSVar$ Alt | BranchConditionSVarCompare$ GE1 | TrueSubAbility$ Two | FalseSubAbility$ One\n\
         SVar:Alt:Count$AltCost.1.0\n\
         SVar:Two:DB$ Draw | Defined$ You | NumCards$ 2\n\
         SVar:One:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        branch.abilities[0].contains("Condition::AltCostPaid"),
        "{}",
        branch.abilities[0]
    );

    let opp_lost = read(
        "Name:SpectacleWatcher\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ Lost | SVarCompare$ GE1 | Execute$ Draw\n\
         SVar:Lost:PlayerCountOpponents$HasPropertyLostLifeThisTurn\n\
         SVar:Draw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        opp_lost.abilities[0].contains("Condition::OpponentLostLifeThisTurn"),
        "{}",
        opp_lost.abilities[0]
    );

    let cast_self = read(
        "Name:TitanCast\nManaCost:8\nTypes:Creature\nPT:8/8\n\
         T:Mode$ SpellCast | ValidCard$ Card.Self | Execute$ Draw2\n\
         SVar:Draw2:DB$ Draw | Defined$ You | NumCards$ 2",
    );
    assert!(
        cast_self.abilities[0].contains("Trigger::SpellCast(&Filter::This)"),
        "{}",
        cast_self.abilities[0]
    );
    let heroic = read(
        "Name:HeroicAllowed\nTypes:Creature\nPT:1/1\n\
         T:Mode$ SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Card.Self | TriggerZones$ Battlefield | Execute$ Draw\n\
         SVar:Draw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        heroic.abilities[0].contains("Trigger::HEROIC"),
        "{}",
        heroic.abilities[0]
    );
    assert!(refused(
        "Name:HeroicNoZone\nTypes:Creature\nPT:1/1\n\
         T:Mode$ SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Card.Self | Execute$ Draw\n\
         SVar:Draw:DB$ Draw | Defined$ You | NumCards$ 1"
    ));
}

#[test]
fn wave7_mill_take_one_and_remembered_sacrifice_rules() {
    let mill_take = read(
        "Name:MilledFind\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ Mill | Defined$ You | NumCards$ 4 | RememberMilled$ True | SubAbility$ Take\n\
         SVar:Take:DB$ ChangeZone | Origin$ Graveyard,Exile | Destination$ Hand | Hidden$ True | Optional$ True | ChangeType$ Permanent.IsRemembered | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        mill_take.abilities[0].contains("Effect::MillMayTakeOne { amount: Amount::Fixed(4)"),
        "{}",
        mill_take.abilities[0]
    );
    let mandatory_mill = read(
        "Name:MandatoryMillTake\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ Mill | Defined$ You | NumCards$ 4 | RememberMilled$ True | SubAbility$ Take\n\
         SVar:Take:DB$ ChangeZone | Origin$ Graveyard,Exile | Destination$ Hand | Hidden$ True | Mandatory$ True | ChangeType$ Creature.IsRemembered",
    );
    assert!(
        mandatory_mill.abilities[0].contains("Effect::CaptureAffected")
            && mandatory_mill.abilities[0].contains("ChooseZone::Remembered")
            && mandatory_mill.abilities[0].contains("min: 1,"),
        "{}",
        mandatory_mill.abilities[0]
    );
    assert_eq!(
        refusal_reason(
            &parse(
                "Name:UnmodelledMillTake\nManaCost:1 G\nTypes:Sorcery\n\
                 A:SP$ Mill | Defined$ You | NumCards$ 4 | RememberMilled$ True | SubAbility$ Take\n\
                 SVar:Take:DB$ ChangeZone | Origin$ Graveyard,Exile | Destination$ Hand | Hidden$ True | Mandatory$ True | ForgetOnMoved$ Graveyard | ChangeType$ Creature.IsRemembered"
            ),
            &cats(),
            None,
        )
        .as_deref(),
        Some("unclaimed parameter `Mill.RememberMilled`")
    );

    let sac_then = read(
        "Name:SacForCards\nTypes:Artifact\n\
         A:AB$ Sacrifice | Cost$ T | Defined$ You | SacValid$ Creature | Optional$ True | RememberSacrificed$ True | SubAbility$ Draw\n\
         SVar:Draw:DB$ Draw | Defined$ You | NumCards$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        sac_then.abilities[0].contains(
            "Effect::PlayerMayPayCostThen { player: PlayerRel::You, cost: &CostPart::Sacrifice("
        ),
        "{}",
        sac_then.abilities[0]
    );

    let sac_or = read(
        "Name:SacOrHurt\nTypes:Creature\nPT:6/6\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Sac\n\
         SVar:Sac:DB$ Sacrifice | Defined$ You | SacValid$ Creature.Other | Optional$ True | RememberSacrificed$ True | SubAbility$ Hurt\n\
         SVar:Hurt:DB$ DealDamage | Defined$ You | NumDmg$ 5 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ0 | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        sac_or.abilities[0].contains(
            "Effect::PlayerMayPayCostOr { player: PlayerRel::You, cost: &CostPart::Sacrifice("
        ),
        "{}",
        sac_or.abilities[0]
    );

    let can_sac = read(
        "Name:PitCheck\nTypes:Creature\nPT:7/7\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Sac\n\
         SVar:Sac:DB$ Sacrifice | Defined$ You | SacValid$ Creature.Other | RememberSacrificed$ True | SubAbility$ Hurt\n\
         SVar:Hurt:DB$ DealDamage | Defined$ You | NumDmg$ 7 | ConditionCheckSVar$ SacCnt | ConditionSVarCompare$ LT1 | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:SacCnt:Remembered$Amount",
    );
    assert!(
        can_sac.abilities[0].contains("Condition::CanSacrifice("),
        "{}",
        can_sac.abilities[0]
    );

    let sac_and_if = read(
        "Name:SacAndCheck\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Sacrifice | Defined$ You | SacValid$ Creature | RememberSacrificed$ True | SubAbility$ Bonus\n\
         SVar:Bonus:DB$ GainLife | Defined$ You | LifeAmount$ 3 | ConditionDefined$ Remembered | ConditionPresent$ Artifact | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        sac_and_if.abilities[0].contains("Effect::SacrificeAndIf {"),
        "{}",
        sac_and_if.abilities[0]
    );

    let sac_opt_only = read(
        "Name:MaySacSelf\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Sac\n\
         SVar:Sac:DB$ Sacrifice | Optional$ True",
    );
    assert!(
        sac_opt_only.abilities[0].contains("Effect::MayDo { effects: &[Effect::SacrificeSelf] }"),
        "{}",
        sac_opt_only.abilities[0]
    );
}

#[test]
fn wave7_change_zone_dig_tap_untap_and_gain_control_rules() {
    let hand_mand = read(
        "Name:MustDrop\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Hand | Destination$ Battlefield | ChangeType$ Creature.YouOwn | Mandatory$ True",
    );
    assert!(
        hand_mand.abilities[0].contains(
            "Effect::PutFromHandOntoBattlefield { tapped: false, filter: &Filter::CREATURE, mana_value: None, optional: false }"
        ),
        "{}",
        hand_mand.abilities[0]
    );

    let rand_gy = read(
        "Name:RandomRegrow\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Hand | Hidden$ True | AtRandom$ True | ChangeType$ Creature.YouOwn",
    );
    assert!(
        rand_gy.abilities[0].contains("Effect::RandomGraveyardToHand {"),
        "{}",
        rand_gy.abilities[0]
    );

    let blink_targets = read(
        "Name:TargetFlicker\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Creature.YouCtrl | Origin$ Battlefield | Destination$ Exile | RememberTargets$ True | SubAbility$ Ret\n\
         SVar:Ret:DB$ ChangeZone | Defined$ Remembered | Origin$ All | Destination$ Battlefield | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        blink_targets.abilities[0].contains("Effect::Blink { target:"),
        "{}",
        blink_targets.abilities[0]
    );

    let linked_hand = read(
        "Name:ReturnExiled\nTypes:Artifact\n\
         A:AB$ ChangeZoneAll | Cost$ 2 Sac<1/CARDNAME> | Origin$ Exile | Destination$ Hand | ChangeType$ Card.ExiledWithSource | Hidden$ True",
    );
    assert!(
        linked_hand.abilities[0].contains("Effect::ReturnLinkedExile { to: ZoneRef::Hand }"),
        "{}",
        linked_hand.abilities[0]
    );

    let dig_shuffle = read(
        "Name:DigShuffle\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ DigUntil | Valid$ Creature | FoundDestination$ Battlefield | RevealedDestination$ Library | RevealedLibraryPosition$ -1 | Shuffle$ True",
    );
    assert!(
        dig_shuffle.abilities[0].contains("Effect::RevealUntilMatching {")
            && dig_shuffle.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::You }"),
        "{}",
        dig_shuffle.abilities[0]
    );

    let tap_self_and_untap_tgt = read(
        "Name:TapUntapSub\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ 1 | SubAbility$ Unt\n\
         SVar:Unt:DB$ Untap | Defined$ Targeted",
    );
    assert!(
        tap_self_and_untap_tgt.abilities[0].contains("Effect::UntapTarget"),
        "{}",
        tap_self_and_untap_tgt.abilities[0]
    );
    let loot_one = read(
        "Name:LootOne\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ Loot\n\
         SVar:Loot:AB$ Discard | Defined$ You | Mode$ TgtChoose | Cost$ Draw<1/You>",
    );
    assert!(
        loot_one.abilities[0].contains(
            "Effect::MayDo { effects: &[Effect::draw(1), Effect::DiscardForPlayers { who: PlayerRel::You, count: 1 }] }"
        ),
        "{}",
        loot_one.abilities[0]
    );

    let gain_all = read(
        "Name:StealAll\nManaCost:5 U U\nTypes:Sorcery\n\
         A:SP$ GainControl | AllValid$ Artifact | NewController$ You",
    );
    assert!(
        gain_all.abilities[0].contains("Effect::GainControlAll {"),
        "{}",
        gain_all.abilities[0]
    );
    let gain_tapped = read(
        "Name:SirenSteal\nTypes:Creature\nPT:1/1\n\
         A:AB$ GainControl | Cost$ T | ValidTgts$ Creature | LoseControl$ Untap,LeavesPlay,LoseControl",
    );
    assert!(
        gain_tapped.abilities[0]
            .contains("Duration::WhileSourceTapped { control: true, power_limited: false }"),
        "{}",
        gain_tapped.abilities[0]
    );
    let populate =
        read("Name:PopSpell\nManaCost:2 G\nTypes:Instant\nA:SP$ CopyPermanent | Populate$ True");
    assert!(
        populate.statics.contains("Filter::IsToken") && !populate.statics.contains("Filter::TOKEN"),
        "{}",
        populate.statics
    );
}

#[test]
fn wave8b_command_zone_triggers_and_commander_conditions() {
    let eminence = read(
        "Name:EminenceCmdr\nTypes:Legendary Creature\nPT:3/3\n\
         T:Mode$ AttackersDeclared | ValidAttackers$ Creature.YouCtrl | TriggerZones$ Command | \
         PresentZone$ Command | IsPresent$ Card.StrictlySelf | Execute$ Draw1\n\
         SVar:Draw1:DB$ Draw | NumCards$ 1",
    );
    assert!(
        eminence.abilities[0].contains("zone = TriggerZone::Command")
            && eminence.abilities[0].contains("Condition::SourceInZone(ZoneRef::Command)"),
        "{}",
        eminence.abilities[0]
    );

    let both_zones = read(
        "Name:DualZoneCmdr\nTypes:Legendary Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Command,Battlefield | Execute$ Gain1\n\
         SVar:Gain1:DB$ GainLife | LifeAmount$ 1",
    );
    assert!(
        both_zones.abilities[0].contains("zone = TriggerZone::BattlefieldOrCommand"),
        "{}",
        both_zones.abilities[0]
    );

    let lieutenant = read(
        "Name:CmdrGuard\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ You | TriggerZones$ Battlefield | \
         IsPresent$ Card.IsCommander+YouOwn+YouCtrl | Execute$ Gain2\n\
         SVar:Gain2:DB$ GainLife | LifeAmount$ 2",
    );
    assert!(
        lieutenant.abilities[0].contains("Condition::ControlYourCommander"),
        "{}",
        lieutenant.abilities[0]
    );

    let cond_spell = read(
        "Name:CmdrCheckSpell\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ GainLife | LifeAmount$ 3 | ConditionPresent$ Card.IsCommander+YouOwn+YouCtrl",
    );
    assert!(
        cond_spell.abilities[0].contains("Condition::ControlYourCommander"),
        "{}",
        cond_spell.abilities[0]
    );

    assert!(refused(
        "Name:BadZone\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Hand | Execute$ G\n\
         SVar:G:DB$ GainLife | LifeAmount$ 1"
    ));
    assert!(refused(
        "Name:SelfCmdEtb\nTypes:Creature\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | TriggerZones$ Command | Execute$ G\n\
         SVar:G:DB$ GainLife | LifeAmount$ 1"
    ));
    assert!(refused(
        "Name:BadPresentZone\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Command | \
         PresentZone$ Library | IsPresent$ Card.StrictlySelf | Execute$ G\n\
         SVar:G:DB$ GainLife | LifeAmount$ 1"
    ));
}

#[test]
fn wave8b_goad_and_goad_all() {
    let single = read(
        "Name:GoadOne\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ Goad | ValidTgts$ Creature",
    );
    assert!(
        single.abilities[0]
            .contains("Effect::Goad { target: TargetSpec::Object(&Filter::CREATURE) }"),
        "{}",
        single.abilities[0]
    );

    let multi = read(
        "Name:GoadTwo\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ Goad | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 2",
    );
    assert!(
        multi.abilities[0].contains("TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)")
            && multi.abilities[0].contains("Effect::Goad {"),
        "{}",
        multi.abilities[0]
    );

    let goad_opp = read(
        "Name:GoadAllOpp\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ Goad | Defined$ Valid Creature.OppCtrl",
    );
    assert!(
        goad_opp.abilities[0].contains("Effect::GoadAll {")
            && goad_opp.abilities[0].contains("controlled_by: None"),
        "{}",
        goad_opp.abilities[0]
    );

    let goad_player = read(
        "Name:GoadSeat\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ Goad | ValidTgts$ Player | Defined$ Valid Creature.ControlledBy TargetedPlayer",
    );
    assert!(
        goad_player.abilities[0].contains("Effect::GoadAll {")
            && goad_player.abilities[0].contains("controlled_by: Some(PlayerRel::Chosen)"),
        "{}",
        goad_player.abilities[0]
    );

    assert!(refused(
        "Name:PermGoad\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ Goad | ValidTgts$ Creature | Duration$ Permanent"
    ));
    assert!(refused(
        "Name:RemGoad\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ Goad | ValidTgts$ Creature | RememberGoaded$ True"
    ));
}

#[test]
fn wave8b_chosen_color_protection_and_sweeps() {
    let prot_all = read(
        "Name:ColorShieldAll\nManaCost:W\nTypes:Instant\n\
         A:SP$ ChooseColor | Defined$ You | SubAbility$ Prot\n\
         SVar:Prot:DB$ ProtectionAll | ValidCards$ Creature.White+YouCtrl | Gains$ ChosenColor",
    );
    assert!(
        prot_all.abilities[0].contains("Effect::ChooseColor")
            && prot_all.abilities[0].contains("Effect::GrantProtectionFromChosenColorUntilEot {"),
        "{}",
        prot_all.abilities[0]
    );

    let standalone_choice = read(
        "Name:GraveShield\nTypes:Creature\nPT:3/3\n\
         A:AB$ ProtectionAll | Cost$ 2 W | ActivationZone$ Graveyard | ValidCards$ Creature.YouCtrl | Gains$ Choice | Choices$ AnyColor",
    );
    assert!(
        standalone_choice.abilities[0].contains("Effect::ChooseColor")
            && standalone_choice.abilities[0]
                .contains("Effect::GrantProtectionFromChosenColorUntilEot {")
            && standalone_choice.abilities[0].contains("ActivationZone::Graveyard"),
        "{}",
        standalone_choice.abilities[0]
    );

    let bounce_color = read(
        "Name:ColorBounce\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ ChooseColor | Defined$ You | SubAbility$ Sweep\n\
         SVar:Sweep:DB$ ChangeZoneAll | ChangeType$ Permanent.ChosenColor | Origin$ Battlefield | Destination$ Hand",
    );
    assert!(
        bounce_color.abilities[0].contains("Effect::ChooseColor")
            && bounce_color.abilities[0].contains("Effect::ReturnAllToHand {"),
        "{}",
        bounce_color.abilities[0]
    );

    let discard_color = read(
        "Name:ColorDiscard\nManaCost:2 B B\nTypes:Sorcery\n\
         A:SP$ ChooseColor | Defined$ You | SubAbility$ Disc\n\
         SVar:Disc:DB$ Discard | ValidTgts$ Player | Mode$ RevealDiscardAll | DiscardValid$ Card.ChosenColor",
    );
    assert!(
        discard_color.abilities[0].contains("Effect::ChooseColor")
            && discard_color.abilities[0].contains("Effect::RevealHand {")
            && discard_color.abilities[0].contains("Effect::DiscardMatching {"),
        "{}",
        discard_color.abilities[0]
    );

    assert!(refused(
        "Name:BadColorOr\nManaCost:W\nTypes:Instant\n\
         A:SP$ ChooseColor | Defined$ You | OrColors$ True | SubAbility$ Prot\n\
         SVar:Prot:DB$ ProtectionAll | ValidCards$ Creature.YouCtrl | Gains$ ChosenColor"
    ));
    assert!(refused(
        "Name:BadProtDur\nManaCost:W\nTypes:Instant\n\
         A:SP$ ProtectionAll | ValidCards$ Creature.YouCtrl | Gains$ Choice | Choices$ AnyColor | Duration$ Permanent"
    ));
}

#[test]
fn wave8b_chosen_color_reveal_hand_damage_counts_remembered_cards() {
    // Synthetic grammar fixture, not a corpus card: the reference remembers
    // the revealed hand only to count its chosen-color cards immediately.
    let body = read(
        "Name:Private chromatic dragon\nManaCost:4 R\nTypes:Creature Dragon\nPT:4/4\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | OptionalDecider$ You | Execute$ Pick | TriggerZones$ Battlefield | TriggerDescription$ Whenever CARDNAME deals combat damage to a player, you may pay {2}{R}. If you do, choose a color, then that player reveals their hand and CARDNAME deals damage to that player equal to the number of cards of that color revealed this way.\n\
         SVar:Pick:AB$ ChooseColor | Cost$ 2 R | Defined$ You | SubAbility$ Show\n\
         SVar:Show:DB$ RevealHand | Defined$ TriggeredTarget | RememberRevealed$ True | SubAbility$ Burn\n\
         SVar:Burn:DB$ DealDamage | Defined$ TriggeredTarget | NumDmg$ N | SubAbility$ Forget\n\
         SVar:Forget:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:N:Remembered$Valid Card.ChosenColor",
    );
    let ability = &body.abilities[0];
    for expected in [
        "Effect::PlayerMayPayManaThen",
        "Effect::ChooseColor",
        "Effect::RevealHand { who: PlayerRel::DamagedPlayer }",
        "Amount::CountOf",
        "Filter::OfSourceChosenColor",
        "ZoneSel::HandOf(PlayerRel::DamagedPlayer)",
        "TargetSpec::Player(PlayerRel::DamagedPlayer)",
    ] {
        assert!(
            ability.contains(expected),
            "missing `{expected}`: {ability}"
        );
    }
}

#[test]
fn wave8b_repeat_each_domains_and_refusals() {
    let each_discard = read(
        "Name:EachDisc\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Disc\n\
         SVar:Disc:DB$ Discard | Defined$ Player.IsRemembered | NumCards$ 1 | Mode$ TgtChoose",
    );
    assert!(
        each_discard.abilities[0].contains("Effect::RepeatEach { domain: RepeatDomain::EachPlayer")
            && each_discard.abilities[0]
                .contains("Effect::DiscardForPlayers { who: PlayerRel::EventPlayer, count: 1 }"),
        "{}",
        each_discard.abilities[0]
    );

    let half_life = read(
        "Name:OppHalf\nManaCost:4 B\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatPlayers$ Opponent | RepeatSubAbility$ Loss\n\
         SVar:Loss:DB$ LoseLife | Defined$ Player.IsRemembered | LifeAmount$ Half\n\
         SVar:Half:PlayerCountRemembered$LifeTotal/HalfUp",
    );
    assert!(
        half_life.abilities[0].contains("RepeatDomain::EachOpponent")
            && half_life.abilities[0].contains(
                "Amount::Half { base: &Amount::LifeTotal(PlayerRel::EventPlayer), round_up: true }"
            ),
        "{}",
        half_life.abilities[0]
    );

    let damage_map = read(
        "Name:NonbasicBurn\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Burn | DamageMap$ True\n\
         SVar:Burn:DB$ DealDamage | Defined$ Remembered | NumDmg$ X\n\
         SVar:X:Count$Valid Land.nonBasic+RememberedPlayerCtrl/Times.2",
    );
    assert!(
        damage_map.abilities[0].contains("Effect::DealDamage {")
            && damage_map.abilities[0].contains("Amount::Times {")
            && damage_map.abilities[0].contains("PlayerRel::Recipient"),
        "{}",
        damage_map.abilities[0]
    );

    let chosen_color_damage_map = read(
        "Name:ChosenColorBurn\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ ChooseColor | Defined$ You | SubAbility$ Repeat\n\
         SVar:Repeat:DB$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Burn | DamageMap$ True\n\
         SVar:Burn:DB$ DealDamage | Defined$ Remembered | NumDmg$ X\n\
         SVar:X:Count$Valid Creature.RememberedPlayerCtrl+ChosenColor",
    );
    assert!(
        chosen_color_damage_map.abilities[0].contains("Effect::ChooseColor")
            && chosen_color_damage_map.abilities[0].contains("Effect::DealDamage {")
            && chosen_color_damage_map.abilities[0].contains("PlayerRel::Recipient")
            && chosen_color_damage_map
                .statics
                .contains("Filter::And(&[Filter::CREATURE, Filter::OfSourceChosenColor])"),
        "{} {}",
        chosen_color_damage_map.statics,
        chosen_color_damage_map.abilities[0]
    );

    let wheel = read(
        "Name:EachWheel\nManaCost:R\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ Shuf\n\
         SVar:Shuf:DB$ ChangeZoneAll | Defined$ Player.IsRemembered | Origin$ Hand | Destination$ Library | LibraryPosition$ -1 | RememberChanged$ True | Shuffle$ True | SubAbility$ DrawX\n\
         SVar:DrawX:DB$ Draw | Defined$ Player.IsRemembered | NumCards$ X | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Amount",
    );
    assert!(
        wheel.abilities[0].contains(
            "Effect::ShuffleIntoLibrary { who: PlayerRel::EachPlayer, hand: true, graveyard: false }, \
             Effect::DrawCardsFor { amount: Amount::ThisWayBy { what: ThisWay::PutIntoLibraryFromHand, who: PlayerRel::Recipient }, who: PlayerRel::EachPlayer }"
        ) && !wheel.abilities[0].contains("Effect::RepeatEach"),
        "{}",
        wheel.abilities[0]
    );

    let perm_loop = read(
        "Name:CounterEach\nManaCost:3 G\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatCards$ Creature.YouCtrl | Zone$ Battlefield | RepeatSubAbility$ Put\n\
         SVar:Put:DB$ PutCounter | Defined$ Remembered | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        perm_loop.abilities[0]
            .contains("RepeatDomain::EachMatchingPermanent(&Filter::YOUR_CREATURE)")
            && perm_loop.abilities[0].contains("Filter::Reference"),
        "{}",
        perm_loop.abilities[0]
    );

    assert!(refused(
        "Name:BadZoneRepeat\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatCards$ Creature | Zone$ Battlefield,Exile | RepeatSubAbility$ G\n\
         SVar:G:DB$ GainLife | LifeAmount$ 1"
    ));
    assert!(refused(
        "Name:BadTgtRepeat\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ D\n\
         SVar:D:DB$ DealDamage | ValidTgts$ Any | NumDmg$ 1"
    ));
}

#[test]
fn wave8b_choose_card_battlefield_and_graveyard() {
    let bf_then = read(
        "Name:PickPing\nTypes:Creature\nPT:3/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Pick\n\
         SVar:Pick:DB$ ChooseCard | Choices$ Creature.YouCtrl+Other | ChoiceZone$ Battlefield | SubAbility$ Dmg\n\
         SVar:Dmg:DB$ DealDamage | Defined$ ChosenCard | NumDmg$ 2 | SubAbility$ Draw1\n\
         SVar:Draw1:DB$ Draw | ConditionDefined$ ChosenCard | ConditionPresent$ Card | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearChosenCard$ True",
    );
    assert!(
        bf_then.abilities[0].contains("Effect::ChooseCard {")
            && bf_then.abilities[0].contains("zone: ChooseZone::Battlefield")
            && bf_then.abilities[0].contains("min: 0, max: Amount::Fixed(1)")
            && bf_then.abilities[0].contains("movement: ChooseMove::None")
            && bf_then.abilities[0].contains("TargetSpec::EventObject"),
        "{}",
        bf_then.abilities[0]
    );

    let gy_reanimate = read(
        "Name:OppGyPick\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ ChooseCard | ValidTgts$ Opponent | Choices$ Creature.TargetedPlayerOwn | ChoiceZone$ Graveyard | Amount$ 1 | Mandatory$ True | SubAbility$ Move\n\
         SVar:Move:DB$ ChangeZone | Defined$ ChosenCard | Origin$ Graveyard | Destination$ Battlefield | GainControl$ True",
    );
    assert!(
        gy_reanimate.abilities[0].contains("chooser: PlayerRel::Chosen")
            && gy_reanimate.abilities[0].contains("zone: ChooseZone::Graveyard(PlayerRel::Chosen)")
            && gy_reanimate.abilities[0].contains("min: 1, max: Amount::Fixed(1)")
            && gy_reanimate.abilities[0]
                .contains("movement: ChooseMove::Battlefield { tapped: false }"),
        "{}",
        gy_reanimate.abilities[0]
    );

    assert!(refused(
        "Name:BadHandPick\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ ChooseCard | ChoiceZone$ Hand | Choices$ Card.YouOwn | Mandatory$ True | SubAbility$ Move\n\
         SVar:Move:DB$ ChangeZone | Defined$ ChosenCard | Origin$ Hand | Destination$ Graveyard"
    ));
    // Wave 27b: `ChooseCard | AtRandom$ True` now lowers onto `Effect::ChooseCardConstrained`.
    let rand_pick = read(
        "Name:RandPick\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ ChooseCard | ChoiceZone$ Battlefield | Choices$ Creature | AtRandom$ True | SubAbility$ Kill\n\
         SVar:Kill:DB$ Destroy | Defined$ ChosenCard",
    );
    assert!(
        rand_pick.abilities[0].contains("Effect::ChooseCardConstrained"),
        "{}",
        rand_pick.abilities[0]
    );
    // Single-card non-You graveyard return without `GainControl$ True` lowers via
    // `MoveAndModify { owner_control: true }`; multi-card (`Amount$ 2`) stays refused.
    let opp_owner_rean = read(
        "Name:OppOwnerRean\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ ChooseCard | ValidTgts$ Opponent | Choices$ Creature.TargetedPlayerOwn | ChoiceZone$ Graveyard | Mandatory$ True | SubAbility$ Move\n\
         SVar:Move:DB$ ChangeZone | Defined$ ChosenCard | Origin$ Graveyard | Destination$ Battlefield",
    );
    assert!(
        opp_owner_rean.abilities[0].contains("zone: ChooseZone::Graveyard(PlayerRel::Chosen)")
            && opp_owner_rean.abilities[0].contains("movement: ChooseMove::None")
            && opp_owner_rean.abilities[0].contains("owner_control: true"),
        "{}",
        opp_owner_rean.abilities[0]
    );
    assert!(refused(
        "Name:BadMultiOppRean\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ ChooseCard | ValidTgts$ Opponent | Choices$ Creature.TargetedPlayerOwn | ChoiceZone$ Graveyard | Amount$ 2 | Mandatory$ True | SubAbility$ Move\n\
         SVar:Move:DB$ ChangeZone | Defined$ ChosenCard | Origin$ Graveyard | Destination$ Battlefield"
    ));
}

#[test]
fn wave8b_peek_reveal_and_change_zone_sweeps() {
    let pure_peek = read(
        "Name:PeekTop\nTypes:Artifact\n\
         A:AB$ PeekAndReveal | Cost$ 1 | NoReveal$ True",
    );
    assert!(
        pure_peek.abilities[0].contains("Effect::PeekAndReveal {")
            && pure_peek.abilities[0].contains("reveal_all: false, reveal_chosen: false")
            && pure_peek.abilities[0].contains("max_pick: 0"),
        "{}",
        pure_peek.abilities[0]
    );

    let kinship = read(
        "Name:KinshipUnit\nTypes:Creature Elf\nPT:2/2\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Kin\n\
         SVar:Kin:DB$ PeekAndReveal | PeekAmount$ 1 | RevealValid$ Card.sharesCreatureTypeWith | RevealOptional$ True | RememberRevealed$ True | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 3 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ EQ1 | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        kinship.abilities[0].contains("Effect::PeekAndReveal {")
            && kinship.abilities[0].contains("reveal_chosen: true")
            && kinship.abilities[0].contains("if_picked: &[Effect::gain_life(3)]"),
        "{}",
        kinship.abilities[0]
    );

    let hand_or_bottom = read(
        "Name:TopPickOrBottom\nTypes:Creature\nPT:3/3\n\
         A:AB$ PeekAndReveal | Cost$ 3 G | PeekAmount$ 1 | RevealValid$ Creature | RevealOptional$ True | RememberRevealed$ True | SubAbility$ ToHand\n\
         SVar:ToHand:DB$ ChangeZone | Defined$ TopOfLibrary | Origin$ Library | Destination$ Hand | ConditionDefined$ Remembered | ConditionPresent$ Creature | ConditionCompare$ EQ1 | SubAbility$ ToBot\n\
         SVar:ToBot:DB$ ChangeZone | Defined$ TopOfLibrary | Origin$ Library | Destination$ Library | LibraryPosition$ -1 | ConditionDefined$ Remembered | ConditionPresent$ Creature | ConditionCompare$ EQ0 | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        hand_or_bottom.abilities[0].contains("picked: PeekPickDest::Hand")
            && hand_or_bottom.abilities[0]
                .contains("rest: PeekRestDest::BottomOfLibrary { random: false }"),
        "{}",
        hand_or_bottom.abilities[0]
    );

    let reveal_top = read(
        "Name:TopCheck\nTypes:Creature\nPT:1/2\n\
         A:AB$ PeekAndReveal | Cost$ 2 | NoPeek$ True | RememberRevealed$ True | SubAbility$ Unt\n\
         SVar:Unt:DB$ Untap | Defined$ Self | ConditionDefined$ Remembered | ConditionPresent$ Card.Land | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        reveal_top.abilities[0].contains("Effect::RevealTop {")
            && reveal_top.abilities[0].contains("if_matches: &[Effect::UntapSelf]"),
        "{}",
        reveal_top.abilities[0]
    );

    let parley = read(
        "Name:ParleyUnit\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Par\n\
         SVar:Par:DB$ PeekAndReveal | Defined$ Player | RememberRevealed$ True | SubAbility$ DrawAll\n\
         SVar:DrawAll:DB$ Draw | Defined$ Player | SubAbility$ Counter\n\
         SVar:Counter:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Valid Card.nonLand",
    );
    assert!(
        parley.abilities[0].contains("Effect::RepeatEach { domain: RepeatDomain::EachPlayer")
            && parley.abilities[0].contains("Effect::RevealTop {")
            && parley.abilities[0].contains("ThisWay::Revealed("),
        "{}",
        parley.abilities[0]
    );

    let reveal_counted = read(
        "Name:HandCountLife\nManaCost:W\nTypes:Instant\n\
         A:SP$ Reveal | Defined$ You | RevealValid$ Card.White | AnyNumber$ True | RememberRevealed$ True | SubAbility$ Life\n\
         SVar:Life:DB$ GainLife | LifeAmount$ X | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Amount/Times.2",
    );
    assert!(
        reveal_counted.abilities[0].contains("Effect::RevealFromHand {")
            && reveal_counted.abilities[0].contains(
                "Amount::Times { base: &Amount::ThisWay(ThisWay::Revealed(&Filter::Any)), factor: 2 }"
            ),
        "{}",
        reveal_counted.abilities[0]
    );
    assert!(refused(
        "Name:RandHandRev\nManaCost:U\nTypes:Instant\n\
         A:SP$ Reveal | Defined$ You | Random$ True"
    ));
    assert!(refused(
        "Name:MandFilteredRev\nManaCost:U\nTypes:Instant\n\
         A:SP$ Reveal | Defined$ You | RevealValid$ Card.Blue"
    ));
}

#[test]
fn wave9b_reveal_from_hand_counted_pump_target_and_self() {
    let reveal_pump_target = read(
        "Name:GreenScent\nManaCost:G\nTypes:Instant\n\
         A:SP$ Reveal | Defined$ You | RevealValid$ Card.Green | AnyNumber$ True | RememberRevealed$ True | SubAbility$ Pump\n\
         SVar:Pump:DB$ Pump | ValidTgts$ Creature | NumAtt$ +X | NumDef$ +X | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Amount",
    );
    assert!(
        reveal_pump_target.abilities[0].contains(
            "Effect::PumpTarget { power: Amount::ThisWay(ThisWay::Revealed(&Filter::Any)), \
             toughness: Amount::ThisWay(ThisWay::Revealed(&Filter::Any)), \
             keywords: KeywordSet::EMPTY, duration: Duration::UntilEndOfTurn }"
        ),
        "{}",
        reveal_pump_target.abilities[0]
    );
    let reveal_pump_self = read(
        "Name:GreenScentBeast\nManaCost:2 G\nTypes:Creature Beast\nPT:2/2\n\
         A:AB$ Reveal | Cost$ G | Defined$ You | RevealValid$ Card.Green | AnyNumber$ True | RememberRevealed$ True | SubAbility$ Pump\n\
         SVar:Pump:DB$ Pump | Defined$ Self | NumAtt$ +X | NumDef$ +X | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Amount",
    );
    assert!(
        reveal_pump_self.abilities[0].contains(
            "Effect::PumpFilter { filter: &Filter::This, controlled_by: None, \
             power: Amount::ThisWay(ThisWay::Revealed(&Filter::Any)), \
             toughness: Amount::ThisWay(ThisWay::Revealed(&Filter::Any)), \
             keywords: KeywordSet::EMPTY, duration: Duration::UntilEndOfTurn }"
        ),
        "{}",
        reveal_pump_self.abilities[0]
    );
}

#[test]
fn wave8b_change_zone_and_phase_check_svar_sweeps() {
    let top_tutor = read(
        "Name:TopTutor\nManaCost:G\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Library | LibraryPosition$ 0 | ChangeType$ Creature | ChangeNum$ 1",
    );
    assert!(
        top_tutor.abilities[0].contains("Find::TOP_OF_LIBRARY"),
        "{}",
        top_tutor.abilities[0]
    );

    let exile_enchanted = read(
        "Name:ExileHost\nManaCost:1 W\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         A:AB$ ChangeZone | Cost$ 2 W | Defined$ Enchanted | Origin$ Battlefield | Destination$ Exile",
    );
    assert!(
        exile_enchanted
            .abilities
            .iter()
            .any(|a| a.contains("Effect::ExileAll { filter: &Filter::AttachedToBySource")),
        "{:?}",
        exile_enchanted.abilities
    );

    let phase_svar = read(
        "Name:MorbidPhase\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | CheckSVar$ X | SVarCompare$ GE1 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:X:Count$ThisTurnEntered_Graveyard_from_Battlefield_Creature",
    );
    assert!(
        phase_svar.abilities[0].contains("Condition::CreaturesDiedThisTurnAtLeast(1)"),
        "{}",
        phase_svar.abilities[0]
    );

    // An Aura that pays for the ability still names the creature it was on.
    let paid = read(
        "Name:SacAuraExile\nManaCost:1 W\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         A:AB$ ChangeZone | Cost$ 2 W Sac<1/CARDNAME> | Defined$ Enchanted | Origin$ Battlefield | Destination$ Exile",
    );
    assert!(
        paid.abilities
            .iter()
            .any(|a| a.contains("Effect::ExileAll { filter: &Filter::AttachedToBySource")),
        "{:?}",
        paid.abilities
    );
    assert!(refused(
        "Name:BotTutor\nManaCost:G\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Library | LibraryPosition$ -1 | ChangeType$ Creature"
    ));
}

#[test]
fn wave9b_exile_top_with_permission_windows_mana_and_variable_count() {
    let var_x = read(
        "Name:XImpulse\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ Dig | Defined$ You | DigNum$ X | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | Imprint$ True | SubAbility$ Play\n\
         SVar:Play:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST | Duration$ UntilTheEndOfYourNextTurn | SubAbility$ Clean\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | MayPlayIgnoreColor$ True | Affected$ Card.IsRemembered+nonLand | AffectedZone$ Exile\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$xPaid",
    );
    assert!(
        var_x.abilities[0].contains(
            "Effect::ExileTopWithPermission { who: PlayerRel::You, count: Amount::X, \
             permission: ExilePermission::cast(PlayWindow::ThroughYourNextTurn).spend_mana_as_any_color() }"
        ),
        "{}",
        var_x.abilities[0]
    );

    let while_exiled = read(
        "Name:VaultScout\nManaCost:2 R\nTypes:Creature Rogue\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Defined$ TopOfLibrary | DefinedPlayer$ Opponent | Origin$ Library | Destination$ Exile | RememberChanged$ True | ForgetOtherRemembered$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST | Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Clean\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | MayPlayIgnoreType$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile | Description$ You may play that card for as long as it remains exiled.\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        while_exiled.abilities[0].contains(
            "Effect::ExileTopWithPermission { who: PlayerRel::Opponent, count: Amount::Fixed(1), \
             permission: ExilePermission::play(PlayWindow::WhileExiled).spend_mana_as_any_type() }"
        ),
        "{}",
        while_exiled.abilities[0]
    );

    let while_source = read(
        "Name:RelicKeeper\nManaCost:3 U\nTypes:Artifact\n\
         A:AB$ Dig | Cost$ T | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST | Duration$ Permanent | SubAbility$ Clean\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered+Creature | AffectedZone$ Exile | Description$ You may cast that card for as long as CARDNAME remains on the battlefield.\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        while_source.abilities[0].contains(
            "ExilePermission::cast(PlayWindow::WhileSourceOnBattlefield).with_spell_types(TypeSet::CREATURE)"
        ),
        "{}",
        while_source.abilities[0]
    );

    assert!(refused(
        "Name:ControlTied\nManaCost:2 R\nTypes:Artifact\n\
         A:AB$ Dig | Cost$ T | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST | Duration$ Permanent\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile | Description$ You may play that card for as long as you control CARDNAME."
    ));
    let end_step = read(
        "Name:NextEndStep\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Dig | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST | Duration$ UntilYourNextEndStep\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile",
    );
    assert!(
        end_step.abilities[0].contains("PlayWindow::UntilYourNextEndStep"),
        "{}",
        end_step.abilities[0]
    );
    assert!(refused(
        "Name:FaceDownExile\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Dig | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile | ExileFaceDown$ True | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile"
    ));
    assert!(refused(
        "Name:LimitedPlay\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Dig | Defined$ You | DigNum$ 2 | ChangeNum$ All | DestinationZone$ Exile | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | MayPlayLimit$ 1 | Affected$ Card.IsRemembered | AffectedZone$ Exile"
    ));
}

#[test]
fn wave9b_exile_with_permission_and_grant_linked_exile_permission() {
    let kidnap = read(
        "Name:CorsairRaider\nManaCost:2 U B\nTypes:Creature Pirate\nPT:2/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature.Other | Duration$ UntilHostLeavesPlay | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | StaticAbilities$ ST | RememberObjects$ Remembered | Duration$ Permanent | ForgetOnMoved$ Exile | SubAbility$ Clean\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | MayPlayIgnoreType$ True | Affected$ Card.IsRemembered+nonLand | AffectedZone$ Exile | Description$ You may cast that card.\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        kidnap.abilities[0].contains("Effect::ExileWithPermission { target: TargetSpec::Object(&")
            && kidnap.abilities[0].contains(
                "until: Some(ExileUntil::SourceLeavesBattlefield), \
             permission: ExilePermission::cast(PlayWindow::WhileExiled).spend_mana_as_any_type() }"
            ),
        "{}",
        kidnap.abilities[0]
    );

    let gy_exile = read(
        "Name:GraveRaider\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Instant.OppOwn | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST | ExileOnMoved$ Exile | SubAbility$ Clean\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | MayPlayWithoutManaCost$ True | Affected$ Card.nonLand+IsRemembered | AffectedZone$ Exile\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        gy_exile.abilities[0].contains(
            "Effect::ExileWithPermission { target: TargetSpec::CardInGraveyard(&"
        ) && gy_exile.abilities[0].contains(
            "until: None, permission: ExilePermission::cast(PlayWindow::ThisTurn).without_paying_mana_cost() }"
        ),
        "{}",
        gy_exile.abilities[0]
    );

    let linked_grant = read(
        "Name:VaultBeacon\nManaCost:3 B\nTypes:Artifact\n\
         A:AB$ Effect | Cost$ 2 T | StaticAbilities$ ST | RememberObjects$ ValidExile Card.ExiledWithSource+nonLand | ForgetOnMoved$ Exile\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | MayPlayIgnoreColor$ True | Affected$ Card.ExiledWithEffectSource+nonLand | AffectedZone$ Exile",
    );
    assert!(
        linked_grant.abilities[0].contains(
            "Effect::GrantLinkedExilePermission { permission: ExilePermission::cast(PlayWindow::ThisTurn).spend_mana_as_any_color() }"
        ),
        "{}",
        linked_grant.abilities[0]
    );

    assert!(refused(
        "Name:BadHostLeaveSpell\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature | Duration$ UntilHostLeavesPlay | RememberChanged$ True | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | RememberObjects$ Remembered | StaticAbilities$ ST\n\
         SVar:ST:Mode$ Continuous | MayPlay$ True | Affected$ Card.IsRemembered | AffectedZone$ Exile"
    ));
}

#[test]
fn wave9b_bargain_prototype_conditions_and_amount_splitting() {
    let etb_bargain = read(
        "Name:FaeEnvoy\nManaCost:3 B\nTypes:Creature Faerie\nPT:3/3\nK:Bargain\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self+bargained | Execute$ Drain\n\
         SVar:Drain:DB$ LoseLife | Defined$ Opponent | LifeAmount$ 3",
    );
    assert!(
        etb_bargain.abilities[0]
            .contains("triggered!(Trigger::ETB, &[Effect::LoseLife { amount: Amount::Fixed(3), target: PlayerRel::Opponent }], condition = Some(Condition::Bargained))"),
        "{}",
        etb_bargain.abilities[0]
    );

    let etb_proto = read(
        "Name:ClockworkScout\nManaCost:6\nTypes:Artifact Creature Construct\nPT:5/5\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self+prototyped | Execute$ Draw\n\
         SVar:Draw:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        etb_proto.abilities[0].contains("condition = Some(Condition::Prototyped)"),
        "{}",
        etb_proto.abilities[0]
    );

    let split_pump = read(
        "Name:SweetBind\nManaCost:1 B\nTypes:Instant\nK:Bargain\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ -X | NumDef$ -X | IsCurse$ True\n\
         SVar:X:Count$Bargained.5.3",
    );
    assert!(
        split_pump.abilities[0].contains("Effect::IfCondition { condition: Condition::Bargained, then: &[Effect::PumpTarget { power: Amount::NegXFixed(5), toughness: Amount::NegXFixed(5)")
            && split_pump.abilities[0].contains("otherwise: &[Effect::PumpTarget { power: Amount::NegXFixed(3), toughness: Amount::NegXFixed(3)"),
        "{}",
        split_pump.abilities[0]
    );

    let svar_and_self_cond = read(
        "Name:LightStrike\nManaCost:W\nTypes:Instant\nK:Bargain\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 3 | ConditionCheckSVar$ B | ConditionSVarCompare$ EQ0 | SubAbility$ Des\n\
         SVar:Des:DB$ Destroy | Defined$ Targeted | ConditionDefined$ Self | ConditionPresent$ Card.bargained\n\
         SVar:B:Count$Bargained.1.0",
    );
    let a = &svar_and_self_cond.abilities[0];
    assert!(
        a.contains("condition: Condition::Not(&Condition::Bargained)")
            && a.contains("condition: Condition::Bargained"),
        "{a}"
    );
}

#[test]
fn wave9b_blink_dig_until_and_opponents_life_lost_sweeps() {
    let event_blink = read(
        "Name:PhaseWarden\nManaCost:2 W\nTypes:Creature Spirit\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Defined$ TriggeredAttackerLKICopy | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ Ret\n\
         SVar:Ret:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        event_blink.abilities[0]
            .contains("Effect::Blink { target: TargetSpec::EventObject, owner_control: true }"),
        "{}",
        event_blink.abilities[0]
    );

    let dig_shuffle = read(
        "Name:RelicReveal\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ DigUntil | Defined$ You | Valid$ Artifact | FoundDestination$ Hand | RevealedDestination$ Library | Shuffle$ True",
    );
    assert!(
        dig_shuffle.abilities[0].contains("Effect::RevealUntilMatching")
            && dig_shuffle.abilities[0].contains("Effect::ShuffleLibrary { who: PlayerRel::You }"),
        "{}",
        dig_shuffle.abilities[0]
    );

    let dig_hand_all = read(
        "Name:VaultHunt\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ DigUntil | Defined$ You | Valid$ Card.nonLand | RevealedDestination$ Hand",
    );
    assert!(
        dig_hand_all.abilities[0]
            .contains("matched: SearchDest::Hand, otherwise: SearchDest::Hand"),
        "{}",
        dig_hand_all.abilities[0]
    );

    let life_lost = read(
        "Name:BloodWatch\nManaCost:2 B\nTypes:Creature Vampire\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | CheckSVar$ L | SVarCompare$ GE4 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:L:Count$LifeOppsLostThisTurn",
    );
    assert!(
        life_lost.abilities[0]
            .contains("Condition::AmountAtLeast(Amount::OpponentsLifeLostThisTurn, 4)"),
        "{}",
        life_lost.abilities[0]
    );

    assert!(refused(
        "Name:SelfDelayedBlink\nManaCost:2 W\nTypes:Creature Spirit\nPT:2/2\n\
         A:AB$ ChangeZone | Cost$ 1 W | Defined$ Self | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ Del\n\
         SVar:Del:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | RememberObjects$ RememberedLKI | Execute$ Ret\n\
         SVar:Ret:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | Destination$ Battlefield"
    ));
}

#[test]
fn wave9b_effect_cost_handsize_permanent_pump_and_if_moved() {
    let hand_size = read(
        "Name:EndlessArchive\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ Effect | StaticAbilities$ Hand | Duration$ Permanent\n\
         SVar:Hand:Mode$ Continuous | Affected$ You | SetMaxHandSize$ Unlimited",
    );
    assert!(
        hand_size.abilities[0].contains(
            "Effect::continuous(&Filter::Any, Modifier::NoMaxHandSize, Duration::Indefinitely)"
        ),
        "{}",
        hand_size.abilities[0]
    );

    let spell_tax = read(
        "Name:SpellDelay\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ Effect | Duration$ UntilYourNextTurn | StaticAbilities$ Tax\n\
         SVar:Tax:Mode$ RaiseCost | ValidCard$ Card.nonCreature | Activator$ Opponent | Type$ Spell | Amount$ 2",
    );
    assert!(
        spell_tax.abilities[0].contains("Modifier::SpellsCostMore(2), Duration::UntilYourNextTurn"),
        "{}",
        spell_tax.abilities[0]
    );

    let spell_discount = read(
        "Name:ForgeDiscount\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Effect | StaticAbilities$ Disc\n\
         SVar:Disc:Mode$ ReduceCost | ValidCard$ Artifact | Activator$ You | Type$ Spell | Amount$ 1",
    );
    assert!(
        spell_discount.abilities[0]
            .contains("Modifier::SpellsCostLess(1), Duration::UntilEndOfTurn"),
        "{}",
        spell_discount.abilities[0]
    );

    let perm_pump = read(
        "Name:IronChimera\nManaCost:4\nTypes:Artifact Creature Construct\nPT:2/2\n\
         A:AB$ Pump | Cost$ Sac<1/CARDNAME> | ValidTgts$ Creature | KW$ First Strike | Duration$ Permanent",
    );
    assert!(
        perm_pump.abilities[0].contains("duration: Duration::Indefinitely"),
        "{}",
        perm_pump.abilities[0]
    );

    let if_bounced = read(
        "Name:RetreatAgent\nManaCost:1 B\nTypes:Creature Rogue\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Bounce\n\
         SVar:Bounce:DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | RememberChanged$ True | SubAbility$ Drain\n\
         SVar:Drain:DB$ LoseLife | Defined$ Opponent | LifeAmount$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Card | SubAbility$ Clean\n\
         SVar:Clean:DB$ Cleanup | ClearRemembered$ True",
    );
    let a = &if_bounced.abilities[0];
    assert!(
        a.contains("Effect::bounce(TargetSpec::ThisObject)")
            && a.contains("Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ReturnedToHand(&Filter::Any)), 1)")
            && a.contains("Effect::LoseLife")
            && a.contains("Effect::gain_life(2)"),
        "{a}"
    );

    // One-shot "next spell" fixed discount (`ForgetOnCast$ Card.YouCtrl`) lowers to `Effect::ReduceNextSpellCost`.
    let one_shot = read(
        "Name:OneShotDiscount\nManaCost:R\nTypes:Instant\n\
         A:SP$ Effect | StaticAbilities$ Disc | ForgetOnCast$ Card.YouCtrl\n\
         SVar:Disc:Mode$ ReduceCost | ValidCard$ Card | Activator$ You | Type$ Spell | Amount$ 1",
    );
    assert!(
        one_shot.abilities[0].contains(
            "Effect::ReduceNextSpellCost { who: PlayerRel::You, filter: &Filter::Any, \
             generic: Amount::Fixed(1), mana: ManaCost::ZERO, colored_only: false, \
             next_only: true, duration: Duration::UntilEndOfTurn }"
        ),
        "{}",
        one_shot.abilities[0]
    );
}

#[test]
fn wave10b_exerted_trigger_and_command_zone() {
    let watcher = read(
        "Name:DesertWatcher\nManaCost:3 W\nTypes:Creature Cleric\nPT:3/2\n\
         T:Mode$ Exerted | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Tap\n\
         SVar:Tap:DB$ Tap | ValidTgts$ Creature.OppCtrl",
    );
    assert!(
        watcher.abilities[0].contains("Trigger::Exerted(&")
            && watcher.abilities[0].contains("Effect::TapTarget"),
        "{}",
        watcher.abilities[0]
    );

    let self_exert = read(
        "Name:SunRunner\nManaCost:2 R\nTypes:Creature Warrior\nPT:2/2\n\
         T:Mode$ Exerted | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ Pump\n\
         SVar:Pump:DB$ Pump | Defined$ TriggeredCard | NumAtt$ +2",
    );
    assert!(
        self_exert.abilities[0].contains("Trigger::EXERTED_THIS")
            && self_exert.abilities[0].contains("Effect::PumpEventObject"),
        "{}",
        self_exert.abilities[0]
    );

    let cmd_blocks = read(
        "Name:VanguardShield\nTypes:Vanguard\n\
         T:Mode$ Blocks | ValidCard$ Creature.YouCtrl | TriggerZones$ Command | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1",
    );
    assert!(
        cmd_blocks.abilities[0].contains("zone = TriggerZone::Command"),
        "{}",
        cmd_blocks.abilities[0]
    );

    assert!(refused(
        "Name:BadExertNoValid\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Exerted | TriggerZones$ Battlefield | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1"
    ));
}

#[test]
fn wave10b_move_counter_and_move_counter_to_event() {
    let from_self = read(
        "Name:CounterRack\nManaCost:4\nTypes:Artifact\n\
         A:AB$ MoveCounter | Cost$ T | Source$ Self | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ 1 | SorcerySpeed$ True",
    );
    assert!(
        from_self.abilities[0].contains(
            "Effect::MoveCounter { from: TargetSlot::This, to: TargetSlot::First, kind: Some(CounterKind::P1P1) }"
        ),
        "{}",
        from_self.abilities[0]
    );

    let to_self = read(
        "Name:CounterLeech\nManaCost:3\nTypes:Artifact Creature Construct\nPT:0/0\n\
         A:AB$ MoveCounter | Cost$ 2 | Defined$ Self | ValidTgts$ Creature.YouCtrl | CounterType$ Any | CounterNum$ 1",
    );
    assert!(
        to_self.abilities[0].contains(
            "Effect::MoveCounter { from: TargetSlot::First, to: TargetSlot::This, kind: None }"
        ),
        "{}",
        to_self.abilities[0]
    );

    let to_event = read(
        "Name:BeaconRelic\nManaCost:3 W\nTypes:Artifact\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Planeswalker.YouCtrl | TriggerZones$ Battlefield | Execute$ Move\n\
         SVar:Move:DB$ MoveCounter | Source$ Self | Defined$ TriggeredCardLKICopy | CounterType$ LOYALTY",
    );
    assert!(
        to_event.abilities[0].contains("Effect::MoveCounterToEvent { kind: CounterKind::Loyalty }"),
        "{}",
        to_event.abilities[0]
    );

    let two_target_move = read(
        "Name:ShiftGrounds\nTypes:Land\n\
         A:AB$ TargetOnly | Cost$ 1 T | ValidTgts$ Permanent.YouCtrl | SubAbility$ Move\n\
         SVar:Move:DB$ MoveCounter | Source$ ParentTarget | ValidTgts$ Permanent | CounterType$ Any | CounterNum$ 1",
    );
    assert!(
        two_target_move.abilities[0].contains(
            "Effect::MoveCounter { from: TargetSlot::First, to: TargetSlot::Second, kind: None }"
        ) && two_target_move.abilities[0].contains("second_targets = Some("),
        "{}",
        two_target_move.abilities[0]
    );

    assert!(refused(
        "Name:MoveAll\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ MoveCounter | Source$ Self | ValidTgts$ Creature | CounterType$ All | CounterNum$ All"
    ));
    let move_unique = read(
        "Name:MoveUnique\nTypes:Land\n\
         A:AB$ TargetOnly | Cost$ 1 T | ValidTgts$ Permanent.YouCtrl | SubAbility$ Move\n\
         SVar:Move:DB$ MoveCounter | Source$ ParentTarget | ValidTgts$ Permanent | TargetUnique$ True | CounterType$ Any | CounterNum$ 1",
    );
    assert!(
        move_unique.abilities[0].contains(
            "Effect::MoveCounter { from: TargetSlot::First, to: TargetSlot::Second, kind: None }"
        ) && move_unique.abilities[0].contains("TargetConstraint::DistinctFromPriorTargetGroups"),
        "{}",
        move_unique.abilities[0]
    );
}

#[test]
fn wave10b_two_target_burn_target_only_and_destroy_slots() {
    let two_burn = read(
        "Name:TwinSpark\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ TargetOnly | ValidTgts$ Creature | SubAbility$ PickPlayer\n\
         SVar:PickPlayer:DB$ TargetOnly | ValidTgts$ Player | SubAbility$ HitBoth\n\
         SVar:HitBoth:DB$ DealDamage | Defined$ Targeted | NumDmg$ 2",
    );
    assert!(
        two_burn.abilities[0]
            .contains("Effect::DealDamageToBothTargetInstances { amount: Amount::Fixed(2) }")
            && two_burn.abilities[0]
                .contains("second_targets = Some(TargetReq::one(TargetSpec::AnyPlayer))"),
        "{}",
        two_burn.abilities[0]
    );

    let boom_shape = read(
        "Name:LandCrack\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Land.YouCtrl | SubAbility$ Second\n\
         SVar:Second:DB$ TargetOnly | ValidTgts$ Land.YouDontCtrl | SubAbility$ Des\n\
         SVar:Des:DB$ Destroy | Defined$ Targeted",
    );
    assert!(
        boom_shape.abilities[0].contains(
            "Effect::DestroyTargetSlots { targets: &[TargetSlot::First, TargetSlot::Second], no_regen: false }"
        ) && boom_shape.abilities[0].contains("second_targets = Some("),
        "{}",
        boom_shape.abilities[0]
    );

    let tap_and_destroy = read(
        "Name:LockBreak\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ Tap | ValidTgts$ Creature | SubAbility$ Des\n\
         SVar:Des:DB$ Destroy | ValidTgts$ Artifact",
    );
    assert!(
        tap_and_destroy.abilities[0].contains("Effect::TapTargetSlot(TargetSlot::First)")
            && tap_and_destroy.abilities[0].contains(
                "Effect::DestroyTargetSlots { targets: &[TargetSlot::Second], no_regen: false }"
            ),
        "{}",
        tap_and_destroy.abilities[0]
    );

    // Direct two-target DealDamage -> DealDamage now lowers via WithSecondTarget; TargetUnique$ on second TargetOnly stays refused.
    let unequal_spark = read(
        "Name:UnequalSpark\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 2 | SubAbility$ HitPlayer\n\
         SVar:HitPlayer:DB$ DealDamage | ValidTgts$ Player | NumDmg$ 3",
    );
    assert!(
        unequal_spark.abilities[0].contains(
            "Effect::WithSecondTarget(&[Effect::DealDamage { amount: Amount::Fixed(3), target: TargetSpec::Player(PlayerRel::Chosen) }])"
        ) && unequal_spark.abilities[0]
            .contains("second_targets = Some(TargetReq::one(TargetSpec::AnyPlayer))"),
        "{}",
        unequal_spark.abilities[0]
    );
    assert!(refused(
        "Name:UniqueCrack\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Land | SubAbility$ Second\n\
         SVar:Second:DB$ TargetOnly | ValidTgts$ Land | TargetUnique$ True | SubAbility$ Des\n\
         SVar:Des:DB$ Destroy | Defined$ Targeted"
    ));
}

#[test]
fn wave10b_targets_for_each_opponent_and_phase_svar_sweeps() {
    let grasp = read(
        "Name:FateGrasp\nManaCost:1 W W\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Permanent.nonLand+OppCtrl | TargetMin$ 0 | TargetMax$ OneEach | TargetsForEachPlayer$ True | Duration$ UntilHostLeavesPlay\n\
         SVar:OneEach:PlayerCountOpponents$Amount",
    );
    assert!(
        grasp.abilities[0].contains("Effect::exile_until(TargetSpec::ObjectOfEachOpponent(")
            && grasp.abilities[0].contains("TargetReq::up_to(TargetSpec::ObjectOfEachOpponent("),
        "{}",
        grasp.abilities[0]
    );

    let each_opp_tap = read(
        "Name:MoradinHammer\nManaCost:2 W\nTypes:Creature Dwarf\nPT:3/3\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Tap\n\
         SVar:Tap:DB$ Tap | ValidTgts$ Creature.OppCtrl | TargetMin$ 0 | TargetMax$ OneEach | TargetsForEachPlayer$ True\n\
         SVar:OneEach:PlayerCountOpponents$Amount",
    );
    assert!(
        each_opp_tap.abilities[0].contains("Effect::TapTarget")
            && each_opp_tap.abilities[0].contains(
                "TargetReq::up_to(TargetSpec::ObjectOfEachOpponent(&Filter::CREATURE), 255)"
            ),
        "{}",
        each_opp_tap.abilities[0]
    );

    let low_hand_and_life = read(
        "Name:TempleFlip\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | CheckSVar$ H | SVarCompare$ GE1 | Execute$ D\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | CheckSVar$ G | SVarCompare$ EQ0 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:H:PlayerCount$HasPropertyHasCardsInHand_Card_LE1\n\
         SVar:G:Count$LifeYouGainedThisTurn",
    );
    assert!(
        low_hand_and_life.abilities[0].contains("Condition::APlayerHandSizeAtMost(1)")
            && low_hand_and_life.abilities[1].contains("Condition::Not(&")
            && low_hand_and_life
                .statics
                .contains("Amount::LifeGainedThisTurn(PlayerRel::You)"),
        "{:?} / {:?}",
        low_hand_and_life.abilities,
        low_hand_and_life.statics
    );

    // `PlayerCountPlayers$Amount` includes controller, so it must NOT use
    // `ObjectOfEachOpponent`; it lowers to `TargetConstraint::OnePerPlayer`.
    let all_players = read(
        "Name:AllPlayersExile\nManaCost:3 W\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature.Other | TargetMin$ 0 | TargetMax$ OneEach | TargetsForEachPlayer$ True | Duration$ UntilHostLeavesPlay\n\
         SVar:OneEach:PlayerCountPlayers$Amount",
    );
    assert!(
        !all_players.abilities[0].contains("ObjectOfEachOpponent")
            && all_players.abilities[0].contains(
                "TargetReq::up_to_one(TargetSpec::Object(&Filter::ANOTHER_CREATURE))\
                 .with_constraint(TargetConstraint::OnePerPlayer)"
            ),
        "{}",
        all_players.abilities[0]
    );
}

#[test]
fn wave10b_pump_kwchoice_prevent_valid_and_self_lki_counters() {
    let kw_choice_self = read(
        "Name:AdaptiveBlade\nManaCost:2 G\nTypes:Creature Beast\nPT:3/3\n\
         A:AB$ Pump | Cost$ 1 | KWChoice$ Reach,Trample,Haste",
    );
    assert!(
        kw_choice_self.abilities[0].contains("Effect::ChooseOne { choices: &[")
            && kw_choice_self.abilities[0].contains("keywords: KeywordSet::REACH")
            && kw_choice_self.abilities[0].contains("keywords: KeywordSet::TRAMPLE")
            && kw_choice_self.abilities[0].contains("keywords: KeywordSet::HASTE"),
        "{}",
        kw_choice_self.abilities[0]
    );

    let kw_choice_team = read(
        "Name:SkyMarshal\nManaCost:4 W\nTypes:Creature Angel\nPT:4/4\n\
         T:Mode$ Phase | Phase$ BeginCombat | TriggerZones$ Battlefield | Execute$ Pick\n\
         SVar:Pick:DB$ Pump | Defined$ Valid Creature.YouCtrl | KWChoice$ First Strike,Lifelink",
    );
    assert!(
        kw_choice_team.abilities[0].contains("Effect::ChooseOne { choices: &[")
            && kw_choice_team.abilities[0].contains("filter: &Filter::YOUR_CREATURE")
            && kw_choice_team.abilities[0].contains("KeywordSet::FIRST_STRIKE")
            && kw_choice_team.abilities[0].contains("KeywordSet::LIFELINK"),
        "{}",
        kw_choice_team.abilities[0]
    );

    let prevent_both = read(
        "Name:AegisWard\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ +1 | NumDef$ +1 | KW$ Prevent all damage that would be dealt to CARDNAME.",
    );
    assert!(
        prevent_both.abilities[0].contains("Effect::PumpTarget {")
            && prevent_both.abilities[0].contains(
                "Effect::ModifyTargets { modifier: Modifier::PreventDamageFrom(&Filter::Any), duration: Duration::UntilEndOfTurn }"
            ),
        "{}",
        prevent_both.abilities[0]
    );

    let prevent_self_combat = read(
        "Name:MistShade\nManaCost:1 U\nTypes:Creature Illusion\nPT:2/2\n\
         A:AB$ Pump | Cost$ U | Defined$ Self | KW$ Prevent all combat damage that would be dealt to and dealt by CARDNAME.",
    );
    assert!(
        prevent_self_combat.abilities[0]
            .contains("Effect::ModifySource { modifier: Modifier::PreventDamageToIt")
            && prevent_self_combat.abilities[0]
                .contains("Effect::ModifySource { modifier: Modifier::PreventDamageFromIt")
            && !prevent_self_combat.abilities[0].contains("PumpFilter"),
        "{}",
        prevent_self_combat.abilities[0]
    );

    let self_lki_counters = read(
        "Name:AshTracker\nManaCost:3 B\nTypes:Creature Vampire\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | Execute$ DrawN\n\
         SVar:DrawN:DB$ Draw | Defined$ You | NumCards$ X\n\
         SVar:X:TriggeredCard$CardCounters.P1P1/Times.2",
    );
    assert!(
        self_lki_counters.abilities[0].contains(
            "Amount::Times { base: &Amount::CountersOnSource(CounterKind::P1P1), factor: 2 }"
        ),
        "{}",
        self_lki_counters.abilities[0]
    );

    // Another card's counters are the event's, every counter of this card as
    // it last was is `TotalCountersOnSource`.
    let another = read(
        "Name:OtherTracker\nManaCost:3 B\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ DrawN\n\
         SVar:DrawN:DB$ Draw | Defined$ You | NumCards$ X\n\
         SVar:X:TriggeredCard$CardCounters.P1P1",
    );
    assert!(
        another.abilities[0].contains("Amount::EventCounters(CounterKind::P1P1)"),
        "{}",
        another.abilities[0]
    );
    let every_kind = read(
        "Name:AllCounterTracker\nManaCost:3 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | Execute$ DrawN\n\
         SVar:DrawN:DB$ Draw | Defined$ You | NumCards$ X\n\
         SVar:X:TriggeredCard$CardCounters.ALL",
    );
    assert!(
        every_kind.abilities[0].contains("Amount::TotalCountersOnSource"),
        "{}",
        every_kind.abilities[0]
    );
}

#[test]
fn wave10b_hidden_graveyard_and_battlefield_choose_card() {
    let gy_two = read(
        "Name:CryptFeeder\nManaCost:1 B\nTypes:Creature Horror\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ ExTwo\n\
         SVar:ExTwo:DB$ ChangeZone | Hidden$ True | Mandatory$ True | ChangeType$ Card.YouCtrl | ChangeNum$ 2 | DefinedPlayer$ You | Origin$ Graveyard | Destination$ Exile",
    );
    assert!(
        gy_two.abilities[0].contains(
            "Effect::ChooseCard { chooser: PlayerRel::You, zone: ChooseZone::Graveyard(PlayerRel::You), filter: &Filter::Any, min: 2, max: Amount::Fixed(2), movement: ChooseMove::Exile, then: &[] }"
        ),
        "{}",
        gy_two.abilities[0]
    );

    let gy_one_defined_you = read(
        "Name:RotField\nManaCost:1 B B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ ExOne\n\
         SVar:ExOne:DB$ ChangeZone | Hidden$ True | Mandatory$ True | ChangeType$ Card | ChangeNum$ 1 | DefinedPlayer$ You | Origin$ Graveyard | Destination$ Exile",
    );
    assert!(
        gy_one_defined_you.abilities[0].contains(
            "Effect::ChooseFromYourGraveyard { filter: &Filter::Any, destination: SearchDest::Exile, tapped: false, optional: false }"
        ),
        "{}",
        gy_one_defined_you.abilities[0]
    );

    let def_exile_two = read(
        "Name:VoidCrusher\nManaCost:7\nTypes:Creature Eldrazi\nPT:7/5\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ ExTwo\n\
         SVar:ExTwo:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | DefinedPlayer$ TriggeredDefendingPlayer | Mandatory$ True | ChangeType$ Permanent | ChangeNum$ 2 | Chooser$ DefendingPlayer | Hidden$ True",
    );
    assert!(
        def_exile_two.abilities[0].contains(
            "Effect::ChooseCard { chooser: PlayerRel::DefendingPlayer, zone: ChooseZone::Battlefield, filter: &Filter::ControlledByDefendingPlayer, min: 2, max: Amount::Fixed(2), movement: ChooseMove::Exile, then: &[] }"
        ),
        "{}",
        def_exile_two.abilities[0]
    );

    // Opponent graveyard or multi-player chooser must stay refused.
    assert!(refused(
        "Name:EachReturn\nManaCost:3 B\nTypes:Creature\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ret\n\
         SVar:Ret:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Creature | DefinedPlayer$ Player.Other | ChangeNum$ 1 | Hidden$ True | Optional$ True"
    ));
}

#[test]
fn wave11b_changes_zone_all_sacrificed_and_player_attacked_triggers() {
    let token_batch = read(
        "Name:GroveScout\nManaCost:1 G\nTypes:Creature Elf\nPT:2/2\n\
         T:Mode$ ChangesZoneAll | ValidCards$ Card.token+YouCtrl | Destination$ Battlefield | TriggerZones$ Battlefield | Execute$ Grow\n\
         SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X\n\
         SVar:X:TriggerCount$Amount",
    );
    assert!(
        token_batch.abilities[0].contains(
            "Trigger::ChangesZoneAll { origin: None, destination: Some(ZoneRef::Battlefield),"
        ) && token_batch.abilities[0].contains("exclude_self: false")
            && token_batch.abilities[0].contains("amount: Amount::EventAmount"),
        "{}",
        token_batch.abilities[0]
    );

    let die_batch = read(
        "Name:GraveWatcher\nManaCost:2 B\nTypes:Creature Rogue\nPT:1/3\n\
         T:Mode$ ChangesZoneAll | ValidCards$ Creature.Other | Origin$ Battlefield | Destination$ Graveyard | TriggerZones$ Battlefield | ActivationLimit$ 1 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        die_batch.abilities[0].contains(
            "Trigger::ChangesZoneAll { origin: Some(ZoneRef::Battlefield), destination: Some(ZoneRef::Graveyard), filter: &Filter::CREATURE, exclude_self: true }"
        ) && die_batch.abilities[0].contains("once_per_turn = true"),
        "{}",
        die_batch.abilities[0]
    );

    let sac_trig = read(
        "Name:VenomWatcher\nManaCost:2 B\nTypes:Creature Horror\nPT:2/3\n\
         T:Mode$ Sacrificed | ValidCard$ Creature.OppCtrl | TriggerZones$ Battlefield | Execute$ Sting\n\
         SVar:Sting:DB$ Poison | Defined$ TriggeredCardController | Num$ X\n\
         SVar:X:TriggeredCard$CardPower",
    );
    assert!(
        sac_trig.abilities[0].contains("Trigger::Sacrificed { who: PlayerRel::EachOpponent,")
            && sac_trig.abilities[0].contains(
                "Effect::Poison { who: PlayerRel::ControllerOfEvent, amount: Amount::EventPower }"
            ),
        "{}",
        sac_trig.abilities[0]
    );

    let sac_once = read(
        "Name:AshSmelter\nManaCost:2 R\nTypes:Creature Giant\nPT:3/3\n\
         T:Mode$ Sacrificed | ValidCard$ Creature.Other+YouCtrl | TriggerZones$ Battlefield | ActivationLimit$ 1 | Execute$ Ping | TriggerDescription$ Whenever you sacrifice one or more other creatures, CARDNAME deals 1 damage to each opponent. This ability triggers only once each turn.\n\
         SVar:Ping:DB$ DealDamage | Defined$ Opponent | NumDmg$ 1",
    );
    assert!(
        sac_once.abilities[0].contains("Trigger::Sacrificed { who: PlayerRel::You,")
            && sac_once.abilities[0].contains("once_per_turn = true"),
        "{}",
        sac_once.abilities[0]
    );

    // "one or more" Sacrificed without ActivationLimit$ 1 must stay refused.
    assert!(refused(
        "Name:BadBatchSac\nManaCost:2 R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Sacrificed | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Ping | TriggerDescription$ Whenever you sacrifice one or more creatures, CARDNAME deals 1 damage to each opponent.\n\
         SVar:Ping:DB$ DealDamage | Defined$ Opponent | NumDmg$ 1"
    ));

    let curse_attack = read(
        "Name:BaneMark\nManaCost:2 B\nTypes:Enchantment Aura Curse\n\
         T:Mode$ AttackersDeclared | AttackedTarget$ Player.EnchantedBy | TriggerZones$ Battlefield | Execute$ Drain\n\
         SVar:Drain:DB$ LoseLife | Defined$ TriggeredAttackingPlayer | LifeAmount$ X\n\
         SVar:X:TriggerCount$Amount",
    );
    assert!(
        curse_attack.abilities[0].contains("Trigger::PlayerAttacked(PlayerRel::EnchantedPlayer)")
            && curse_attack.abilities[0].contains(
                "Effect::LoseLife { amount: Amount::EventAmount, target: PlayerRel::EventPlayer }"
            ),
        "{}",
        curse_attack.abilities[0]
    );

    let mode_attacked = read(
        "Name:DirectMark\nManaCost:1 W\nTypes:Enchantment\n\
         T:Mode$ Attacked | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Heal\n\
         SVar:Heal:DB$ GainLife | LifeAmount$ X\n\
         SVar:X:TriggerCount$Amount",
    );
    assert!(
        mode_attacked.abilities[0].contains("Trigger::PlayerAttacked(PlayerRel::You)")
            && mode_attacked.abilities[0]
                .contains("Effect::GainLife { amount: Amount::EventAmount }"),
        "{}",
        mode_attacked.abilities[0]
    );
}

#[test]
fn wave11b_manifest_turn_face_up_spell_locks_and_hooks() {
    let manifest_exile = read(
        "Name:VoidShift\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ValidTgts$ Creature | SubAbility$ Man\n\
         SVar:Man:DB$ Manifest | DefinedPlayer$ TargetedController",
    );
    assert!(
        manifest_exile.abilities[0].contains(
            "Effect::ManifestTop { who: PlayerRel::ControllerOfTarget, count: Amount::Fixed(1) }"
        ),
        "{}",
        manifest_exile.abilities[0]
    );

    let dread = read(
        "Name:DreadWhisper\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ ManifestDread",
    );
    assert!(
        dread.abilities[0].contains("Effect::ManifestDread"),
        "{}",
        dread.abilities[0]
    );

    let flip_up = read(
        "Name:UnveilBeacon\nManaCost:2 U\nTypes:Artifact\n\
         A:AB$ SetState | Cost$ T | ValidTgts$ Creature.faceDown | Mode$ TurnFaceUp",
    );
    assert!(
        flip_up.abilities[0].contains("Effect::TurnFaceUp { target: TargetSpec::Object("),
        "{}",
        flip_up.abilities[0]
    );
    let flip_down = read(
        "Name:FlipDown\nManaCost:2 U\nTypes:Artifact\n\
         A:AB$ SetState | Cost$ T | ValidTgts$ Creature | Mode$ TurnFaceDown",
    );
    assert!(
        flip_down.abilities[0].contains("StateTransition::TurnFaceDown(FaceDownSpec::DEFAULT)"),
        "{}",
        flip_down.abilities[0]
    );
    assert!(refused(
        "Name:AlchemyUnspec\nManaCost:2 U\nTypes:Artifact\n\
         A:AB$ SetState | Cost$ T | ValidTgts$ Creature | Mode$ Unspecialize"
    ));

    let lock_target = read(
        "Name:HushChant\nManaCost:W\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Player | RememberObjects$ Targeted | StaticAbilities$ NoCast\n\
         SVar:NoCast:Mode$ CantBeCast | ValidCard$ Card | Caster$ Player.IsRemembered",
    );
    assert!(
        lock_target.abilities[0].contains(
            "Effect::continuous(&Filter::Any, Modifier::PlayersCantCast { who: PlayerRel::Chosen, filter: &Filter::Any }, Duration::UntilEndOfTurn)"
        ),
        "{}",
        lock_target.abilities[0]
    );

    let lock_counter = read(
        "Name:SilentCounter\nManaCost:W U U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | SubAbility$ Lock\n\
         SVar:Lock:DB$ Effect | RememberObjects$ TargetedController | StaticAbilities$ NoCast\n\
         SVar:NoCast:Mode$ CantBeCast | ValidCard$ Card | Caster$ Player.IsRemembered",
    );
    assert!(
        lock_counter.abilities[0].contains(
            "Modifier::PlayersCantCast { who: PlayerRel::ControllerOfTarget, filter: &Filter::Any }"
        ),
        "{}",
        lock_counter.abilities[0]
    );

    // #326: CopySpellAbility omitting MayChooseTarget$ infers true when Oracle says "you may choose new targets".
    let copy_infer = read(
        "Name:RingEcho\nManaCost:2\nTypes:Artifact\n\
         A:AB$ CopySpellAbility | Cost$ 1 T Sac<1/CARDNAME> | TargetType$ Spell | ValidTgts$ Card.YouCtrl\n\
         Oracle:{1}, {T}, Sacrifice RingEcho: Copy target spell you control. You may choose new targets for the copy.",
    );
    assert!(
        copy_infer.abilities[0].contains("Effect::CopyTargetSpell { mods: &[] }"),
        "{}",
        copy_infer.abilities[0]
    );
    assert!(refused(
        "Name:MandatoryRetarget\nManaCost:2\nTypes:Artifact\n\
         A:AB$ CopySpellAbility | Cost$ T | TargetType$ Spell | ValidTgts$ Card\n\
         Oracle:{T}: Copy target spell. Choose new targets for the copy."
    ));

    // Dune Mover shape: ETB search saying "you may search your library" without Optional$ True is asked before the search.
    let dune = read(
        "Name:SandWalker\nManaCost:2\nTypes:Artifact Creature Golem\nPT:2/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Find | TriggerDescription$ When CARDNAME enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.\n\
         SVar:Find:DB$ ChangeZone | Origin$ Library | Destination$ Library | LibraryPosition$ 0 | ChangeType$ Land.Basic\n\
         Oracle:When SandWalker enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.",
    );
    assert!(
        dune.abilities[0].contains("Effect::MayDo { effects: &[Effect::SearchLibrary {"),
        "{}",
        dune.abilities[0]
    );
}

#[test]
fn wave11b_object_matches_and_amount_compare_conditions() {
    let snare_shape = read(
        "Name:FlameSnare\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature.attacking | KW$ Prevent all damage that would be dealt by CARDNAME. | SubAbility$ Des\n\
         SVar:Des:DB$ Destroy | Defined$ Targeted | ConditionDefined$ Targeted | ConditionPresent$ Creature.Black,Creature.Red",
    );
    assert!(
        snare_shape.abilities[0].contains(
            "Condition::ObjectMatches { what: &TargetSpec::Object(&Filter::Any), filter: &"
        ),
        "{}",
        snare_shape.abilities[0]
    );

    let sac_nontoken = read(
        "Name:SoulCatcher\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Sacrificed | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Grow\n\
         SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | ConditionDefined$ TriggeredCardLKICopy | ConditionNotPresent$ Creature.token",
    );
    assert!(
        sac_nontoken.abilities[0].contains(
            "Condition::Not(&Condition::ObjectMatches { what: &TargetSpec::EventObject, filter: &"
        ),
        "{}",
        sac_nontoken.abilities[0]
    );

    let cmp_trig = read(
        "Name:BalanceRelic\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ MyCreatures | SVarCompare$ NEMyLands | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:MyCreatures:Count$Valid Creature.YouCtrl\n\
         SVar:MyLands:Count$Valid Land.YouCtrl",
    );
    assert!(
        cmp_trig.abilities[0].contains(
            "Condition::AmountCompare { left: &Amount::CountOf { filter: &Filter::YOUR_CREATURE, zone: ZoneSel::Battlefield }, op: AmountCmp::NotEqual, right: &Amount::CountOf { filter: &Filter::YOUR_LAND, zone: ZoneSel::Battlefield } }"
        ),
        "{}",
        cmp_trig.abilities[0]
    );

    let cmp_res = read(
        "Name:PowerCheck\nManaCost:1 G\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ +2 | NumDef$ +2 | SubAbility$ Bonus\n\
         SVar:Bonus:DB$ Draw | NumCards$ 1 | ConditionCheckSVar$ P | ConditionSVarCompare$ NE2\n\
         SVar:P:Targeted$CardPower",
    );
    assert!(
        cmp_res.abilities[0].contains(
            "Condition::AmountCompare { left: &Amount::TargetPower, op: AmountCmp::NotEqual, right: &Amount::Fixed(2) }"
        ),
        "{}",
        cmp_res.abilities[0]
    );

    // Resolution-only TargetPower must stay refused in trigger CheckSVar$.
    assert!(refused(
        "Name:BadTriggerCmp\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ P | SVarCompare$ GE4 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:P:Targeted$CardPower"
    ));
}

#[test]
fn wave11b_pass2_unlocks_and_honesty_guards() {
    // ChangesZoneAll with omitted Destination$ (leaving battlefield) + Sacrificed with inert Origin$/Destination$.
    let ltb_batch = read(
        "Name:ForgeAnvil\nManaCost:B R\nTypes:Artifact\n\
         T:Mode$ ChangesZoneAll | ValidCards$ Artifact.YouCtrl | Origin$ Battlefield | TriggerZones$ Battlefield | PlayerTurn$ True | ActivationLimit$ 1 | Execute$ D\n\
         SVar:D:DB$ Scry | ScryNum$ 1",
    );
    assert!(
        ltb_batch.abilities[0].contains(
            "Trigger::ChangesZoneAll { origin: Some(ZoneRef::Battlefield), destination: None,"
        ),
        "{}",
        ltb_batch.abilities[0]
    );

    let sac_inert = read(
        "Name:TokenWatcher\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Sacrificed | ValidPlayer$ You | ValidCard$ Permanent.token+YouCtrl | Origin$ Any | Destination$ Battlefield | TriggerZones$ Battlefield | Execute$ S\n\
         SVar:S:DB$ Surveil | Amount$ 1",
    );
    assert!(
        sac_inert.abilities[0].contains("Trigger::Sacrificed { who: PlayerRel::You,"),
        "{}",
        sac_inert.abilities[0]
    );

    // Drawn TriggeredPlayer and BecomesTarget TriggeredSourceController bind EventPlayer.
    let draw_burn = read(
        "Name:DrawPunisher\nManaCost:3 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Drawn | ValidCard$ Card.OppOwn | TriggerZones$ Battlefield | Execute$ Ping\n\
         SVar:Ping:DB$ DealDamage | Defined$ TriggeredPlayer | NumDmg$ 1",
    );
    assert!(
        draw_burn.abilities[0].contains("TargetSpec::Player(PlayerRel::EventPlayer)"),
        "{}",
        draw_burn.abilities[0]
    );

    let bolt_back = read(
        "Name:ScaleGuard\nManaCost:2 R R\nTypes:Creature\nPT:4/4\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | TriggerZones$ Battlefield | Execute$ Zap\n\
         SVar:Zap:DB$ DealDamage | Defined$ TriggeredSourceController | NumDmg$ 3",
    );
    assert!(
        bolt_back.abilities[0].contains("TargetSpec::Player(PlayerRel::EventPlayer)"),
        "{}",
        bolt_back.abilities[0]
    );

    // Implicit-Self and optional Transform / TurnFaceUp.
    let opt_transform = read(
        "Name:SunCompass\nManaCost:2\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Flip\n\
         SVar:Flip:DB$ SetState | Mode$ Transform | Optional$ True",
    );
    assert!(
        opt_transform.abilities[0]
            .contains("Effect::MayDo { effects: &[Effect::TransformSource] }"),
        "{}",
        opt_transform.abilities[0]
    );

    // Targeted spell followed by non-targeting ManifestDread / Proliferate / ChangeZoneAll(Graveyard->Exile).
    let bounce_dread = read(
        "Name:EerieGrasp\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ ChangeZone | ValidTgts$ Permanent.nonLand | Origin$ Battlefield | Destination$ Hand | TargetMin$ 0 | TargetMax$ 1 | SubAbility$ Dread\n\
         SVar:Dread:DB$ ManifestDread",
    );
    assert!(
        bounce_dread.abilities[0].contains("Effect::ManifestDread"),
        "{}",
        bounce_dread.abilities[0]
    );

    let reclaim_exile_all = read(
        "Name:MemoryVault\nManaCost:3\nTypes:Artifact\n\
         A:AB$ ChangeZone | Cost$ 2 T | Origin$ Graveyard | Destination$ Hand | ValidTgts$ Card.YouOwn | SubAbility$ Wipe\n\
         SVar:Wipe:DB$ ChangeZoneAll | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card",
    );
    assert!(
        reclaim_exile_all.abilities[0]
            .contains("Effect::ExileGraveyard { player: PlayerRel::EachPlayer }"),
        "{}",
        reclaim_exile_all.abilities[0]
    );

    // Target deals damage equal to its power to source.
    let counter_punch = read(
        "Name:ArenaBrawler\nManaCost:3 R\nTypes:Creature\nPT:4/4\n\
         A:AB$ DealDamage | Cost$ T | ValidTgts$ Creature | NumDmg$ 2 | SubAbility$ Retaliate\n\
         SVar:Retaliate:DB$ DealDamage | DamageSource$ Targeted | Defined$ Self | NumDmg$ TheirP\n\
         SVar:TheirP:Targeted$CardPower",
    );
    assert!(
        counter_punch.abilities[0].contains(
            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::This }"
        ),
        "{}",
        counter_punch.abilities[0]
    );

    // The target, not the spell, deals its power to its own controller.
    let backlash = read(
        "Name:Backlash\nManaCost:1 B R\nTypes:Instant\n\
         A:SP$ Tap | ValidTgts$ Creature.untapped | SubAbility$ DBDamage\n\
         SVar:DBDamage:DB$ DealDamage | Defined$ TargetedController | DamageSource$ Targeted | NumDmg$ X\n\
         SVar:X:Targeted$CardPower",
    );
    assert!(
        backlash.abilities[0]
            .contains("Effect::TargetDealsDamageToController { amount: Amount::TargetPower }"),
        "{}",
        backlash.abilities[0]
    );

    // Effect APIs: CantActivate, CantBlock(&Filter::This), CantAttackYou, AttackTaxMana,
    // UntilHostLeavesPlayOrEOT on EffectSource, and Grace win/loss/life-floor replacements.
}

#[test]
fn wave11b_pass2_effect_apis_graveyard_and_turn_history() {
    let lock_all_act = read(
        "Name:CoilBind\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Permanent | RememberObjects$ Targeted | StaticAbilities$ Lock\n\
         SVar:Lock:Mode$ CantBeActivated | ValidCard$ Card.IsRemembered",
    );
    assert!(
        lock_all_act.abilities[0]
            .contains("Effect::ModifyTargets { modifier: Modifier::CantActivate, duration: Duration::UntilEndOfTurn }"),
        "{}",
        lock_all_act.abilities[0]
    );

    let cant_block_me = read(
        "Name:TunnelCrawler\nManaCost:1 R\nTypes:Creature\nPT:1/1\n\
         A:AB$ Effect | Cost$ 1 R | ValidTgts$ Creature | RememberObjects$ Targeted | StaticAbilities$ NoBlk\n\
         SVar:NoBlk:Mode$ CantBlockBy | ValidAttacker$ Creature.EffectSource | ValidBlocker$ Creature.IsRemembered",
    );
    assert!(
        cant_block_me.abilities[0].contains(
            "Effect::ModifyTargets { modifier: Modifier::CantBlock(&Filter::This), duration: Duration::UntilEndOfTurn }"
        ),
        "{}",
        cant_block_me.abilities[0]
    );

    let tax_and_safe = read(
        "Name:HallowedVow\nManaCost:1 W W\nTypes:Instant\n\
         A:SP$ Effect | Duration$ UntilYourNextTurn | StaticAbilities$ Tax,NoAttack\n\
         SVar:Tax:Mode$ CantAttackUnless | ValidCard$ Creature | Target$ You,Planeswalker.YouCtrl | Cost$ 2\n\
         SVar:NoAttack:Mode$ CantAttack | ValidCard$ Creature | Target$ You",
    );
    assert!(
        tax_and_safe.abilities[0].contains("Modifier::AttackTaxMana { mana: 2 }")
            && tax_and_safe.abilities[0].contains("Modifier::CantAttackYou"),
        "{}",
        tax_and_safe.abilities[0]
    );

    let grace = read(
        "Name:RadiantGrace\nManaCost:W\nTypes:Instant\n\
         A:SP$ Effect | StaticAbilities$ Keep | ReplacementEffects$ NoLose,NoWin,Floor\n\
         SVar:Keep:Mode$ CantLoseLife | ValidPlayer$ You\n\
         SVar:NoLose:Event$ GameLoss | ValidPlayer$ You | Layer$ CantHappen\n\
         SVar:NoWin:Event$ GameWin | ValidPlayer$ Opponent | Layer$ CantHappen | Secondary$ True\n\
         SVar:Floor:Event$ LifeReduced | ValidPlayer$ You.lifeGE1 | Result$ LT1 | IsDamage$ True | ReplaceWith$ Rep\n\
         SVar:Rep:DB$ ReplaceEffect | VarName$ Amount | VarValue$ X\n\
         SVar:X:Count$YourLifeTotal/Minus.1",
    );
    assert!(
        grace.abilities[0].contains("Modifier::CantLoseLife { who: PlayerRel::You }")
            && grace.abilities[0].contains("Modifier::NamedPlayersCantLose(PlayerRel::You)")
            && grace.abilities[0].contains("Modifier::PlayersCantWin(PlayerRel::EachOpponent)")
            && grace.abilities[0]
                .contains("Modifier::DamageLifeLossFloor { players: PlayerRel::You, minimum: 1 }"),
        "{}",
        grace.abilities[0]
    );

    let nimble = read(
        "Name:PastryRunner\nManaCost:1\nTypes:Artifact Creature\nPT:1/1\n\
         A:AB$ Effect | Cost$ 1 | StaticAbilities$ Evade | Duration$ UntilHostLeavesPlayOrEOT\n\
         SVar:Evade:Mode$ CantBlockBy | ValidAttacker$ Creature.EffectSource | ValidBlocker$ Creature.withoutHaste",
    );
    assert!(
        nimble.abilities[0].contains("Effect::ModifySource { modifier: Modifier::CantBeBlockedBy("),
        "{}",
        nimble.abilities[0]
    );

    // Recipient-scoped CantPreventDamage must stay refused.
    assert!(refused(
        "Name:ScopedUnpreventable\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ Effect | StaticAbilities$ NoPrev\n\
         SVar:NoPrev:Mode$ CantPreventDamage | ValidTarget$ Creature"
    ));

    // Untargeted exile from any graveyard via ChooseCard; opponent reanimate without GainControl$ refused.
    let exile_any_gy = read(
        "Name:GraveCleanser\nManaCost:1 W\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ChangeType$ Card | ChangeNum$ 1 | Mandatory$ True | Hidden$ True",
    );
    assert!(
        exile_any_gy.abilities[0].contains(
            "Effect::ChooseCard { chooser: PlayerRel::You, zone: ChooseZone::Graveyard(PlayerRel::EachPlayer),"
        ),
        "{}",
        exile_any_gy.abilities[0]
    );
    assert!(refused(
        "Name:MissingGainCtrl\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Creature.OppOwn | ChangeNum$ 1 | Mandatory$ True | Hidden$ True"
    ));

    // Turn-history CheckSVar condition: EnteredSubtypeUnderYourControlThisTurn.
    let goblin_check = read(
        "Name:WarrenBell\nManaCost:1 R\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ G | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:G:Count$ThisTurnEntered_Battlefield_Goblin.YouCtrl",
    );
    assert!(
        goblin_check.abilities[0].contains(
            "Condition::EnteredSubtypeUnderYourControlThisTurn(&[subtypes::creature::GOBLIN])"
        ),
        "{}",
        goblin_check.abilities[0]
    );
}

#[test]
fn wave12c_wave5b_heroic_enlist_and_bolster() {
    let heroic = read(
        "Name:HeroicScout\nManaCost:1 W\nTypes:Creature\nPT:2/1\n\
         T:Mode$ SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Card.Self | TriggerZones$ Battlefield | Execute$ T\n\
         SVar:T:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        heroic.abilities[0].contains("Trigger::HEROIC"),
        "{}",
        heroic.abilities[0]
    );

    let single_tgt = read(
        "Name:WardWatcher\nManaCost:2 U\nTypes:Creature\nPT:2/3\n\
         T:Mode$ SpellCast | ValidCard$ Instant,Sorcery | ValidActivatingPlayer$ Opponent | TargetsValid$ You,Creature.YouCtrl+inZoneBattlefield | IsSingleTarget$ True | TriggerZones$ Battlefield | Execute$ T\n\
         SVar:T:DB$ Draw | NumCards$ 1",
    );
    assert!(
        single_tgt.abilities[0].contains("Trigger::SpellCastTargeting {")
            && single_tgt.abilities[0].contains("who: PlayerRel::EachOpponent")
            && single_tgt.abilities[0].contains("targets_you: true")
            && single_tgt.abilities[0].contains("only: true"),
        "{}",
        single_tgt.abilities[0]
    );
    assert!(refused(
        "Name:GraveTargetSpell\nManaCost:1 B\nTypes:Creature\nPT:1/1\n\
         T:Mode$ SpellCast | ValidActivatingPlayer$ You | TargetsValid$ Card.inZoneGraveyard | TriggerZones$ Battlefield | Execute$ T\n\
         SVar:T:DB$ Draw | NumCards$ 1"
    ));

    let enlisted = read(
        "Name:EnlistVanguard\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Enlisted | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ T\n\
         SVar:T:DB$ Scry | ScryNum$ 2",
    );
    assert!(
        enlisted.abilities[0].contains("Trigger::ENLISTED_THIS"),
        "{}",
        enlisted.abilities[0]
    );
    assert!(refused(
        "Name:EnlistFilterRefused\nManaCost:2 R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Enlisted | ValidCard$ Card.Self | ValidEnlisted$ Creature.Goblin | TriggerZones$ Battlefield | Execute$ T\n\
         SVar:T:DB$ Draw | NumCards$ 1"
    ));

    let bolster_chain = read(
        "Name:TacticalBolster\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ Tap | ValidTgts$ Creature | SubAbility$ DBBolster\n\
         SVar:DBBolster:DB$ PutCounter | Bolster$ 2",
    );
    assert!(
        bolster_chain.abilities[0].contains("Effect::Bolster(Amount::Fixed(2))"),
        "{}",
        bolster_chain.abilities[0]
    );
    assert!(refused(
        "Name:BolsterRemember\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ PutCounter | Bolster$ 1 | RememberCards$ True"
    ));
}

#[test]
fn wave12c_damage_prevention_effect_and_exchange_control() {
    let fog_pair = read(
        "Name:TruceBlade\nManaCost:W\nTypes:Creature\nPT:1/1\n\
         A:AB$ Effect | Cost$ 1 W | ValidTgts$ Creature | RememberObjects$ Targeted | ExileOnMoved$ Battlefield | ReplacementEffects$ R1,R2\n\
         SVar:R1:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidSource$ Card.IsRemembered\n\
         SVar:R2:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidTarget$ Card.IsRemembered",
    );
    assert!(
        fog_pair.abilities[0].contains(
            "Effect::ModifyTargets { modifier: Modifier::PreventDamageFromIt, duration: Duration::UntilEndOfTurn }"
        ) && fog_pair.abilities[0].contains(
            "Effect::ModifyTargets { modifier: Modifier::PreventDamageToIt, duration: Duration::UntilEndOfTurn }"
        ),
        "{}",
        fog_pair.abilities[0]
    );

    let self_shield = read(
        "Name:SafeGuard\nManaCost:1 W\nTypes:Creature\nPT:1/2\n\
         A:AB$ Effect | Cost$ T | Duration$ UntilHostLeavesPlayOrEOT | ReplacementEffects$ R1\n\
         SVar:R1:Event$ DamageDone | Prevent$ True | ValidTarget$ Card.EffectSource",
    );
    assert!(
        self_shield.abilities[0].contains(
            "Effect::ModifySource { modifier: Modifier::PreventDamageFrom(&Filter::Any), duration: Duration::UntilEndOfTurn }"
        ),
        "{}",
        self_shield.abilities[0]
    );
    assert!(refused(
        "Name:CombatOnlyYouNextTurn\nManaCost:W\nTypes:Instant\n\
         A:SP$ Effect | Duration$ UntilYourNextTurn | ReplacementEffects$ R1\n\
         SVar:R1:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidTarget$ You"
    ));

    let swap = read(
        "Name:ControlSwap\nManaCost:4 U\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Creature | SubAbility$ DBEx\n\
         SVar:DBEx:DB$ ExchangeControl | Defined$ ParentTarget | ValidTgts$ Creature",
    );
    assert!(
        swap.abilities[0].contains("Effect::ExchangeControl")
            && swap.abilities[0].contains("second_targets"),
        "{}",
        swap.abilities[0]
    );
}

#[test]
fn wave12c_remembered_zone_changes_and_exiled_with_guard() {
    let fetch_untap = read(
        "Name:PassageLand\nManaCost:no cost\nTypes:Land\n\
         A:AB$ ChangeZone | Cost$ T Sac<1/CARDNAME> | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.Basic | ChangeTypeDesc$ basic land | Tapped$ True | RememberChanged$ True | SubAbility$ DBUntap\n\
         SVar:DBUntap:DB$ Untap | Defined$ Remembered | ConditionPresent$ Land.YouCtrl | ConditionCompare$ GE4 | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        fetch_untap.abilities[0].contains("Effect::SearchLibrary")
            && fetch_untap.abilities[0].contains("Effect::UntapFound"),
        "{}",
        fetch_untap.abilities[0]
    );

    let gy_exile_cond = read(
        "Name:GraveScavenger\nManaCost:2 G\nTypes:Creature\nPT:3/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ T\n\
         SVar:T:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Card | TargetMin$ 0 | TargetMax$ 1 | RememberChanged$ True | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | Defined$ You | LifeAmount$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Creature | ConditionCompare$ EQ1 | SubAbility$ DBPump\n\
         SVar:DBPump:DB$ Pump | Defined$ Self | NumAtt$ +1 | NumDef$ +1 | ConditionDefined$ Remembered | ConditionPresent$ Creature | ConditionCompare$ EQ0 | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        gy_exile_cond.abilities[0].contains("Condition::ObjectMatches")
            && gy_exile_cond
                .statics
                .contains("Filter::InZone(ZoneRef::Exile)")
            && gy_exile_cond.statics.contains("Filter::Not("),
        "{}\n{}",
        gy_exile_cond.statics,
        gy_exile_cond.abilities[0]
    );

    let reanimate_mod = read(
        "Name:HastyReturn\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature | RememberChanged$ True | SubAbility$ DBPC\n\
         SVar:DBPC:DB$ PutCounter | Defined$ Remembered | CounterType$ P1P1 | CounterNum$ 1 | SubAbility$ DBAnim\n\
         SVar:DBAnim:DB$ Animate | Defined$ Remembered | Duration$ Permanent | Keywords$ Haste | LeaveBattlefield$ Exile | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        reanimate_mod.abilities[0].contains("Effect::GraveyardToBattlefieldModified")
            && reanimate_mod.abilities[0].contains("Some((CounterKind::P1P1, 1))")
            && reanimate_mod.abilities[0].contains("Modifier::AddKeyword(KeywordSet::HASTE)")
            && reanimate_mod.abilities[0].contains("Modifier::ExileInsteadOfLeavingBattlefield"),
        "{}",
        reanimate_mod.abilities[0]
    );

    let archive = read(
        "Name:HiddenArchive\nManaCost:3\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | OptionalDecider$ You | Execute$ TEx\n\
         SVar:TEx:DB$ ChangeZone | Defined$ TopOfLibrary | Origin$ Library | Destination$ Exile | ExileFaceDown$ True\n\
         A:AB$ ChangeZoneAll | Cost$ 5 Sac<1/CARDNAME> | ChangeType$ Card.ExiledWithSource | Origin$ Exile | Destination$ Hand",
    );
    assert!(
        archive.abilities[0].contains("Effect::ExileTopFaceDownLinked")
            && archive.abilities[1].contains("Effect::ReturnLinkedExile { to: ZoneRef::Hand }"),
        "{}\n{}",
        archive.abilities[0],
        archive.abilities[1]
    );

    let thresh_search = read(
        "Name:DeepWander\nManaCost:2 G\nTypes:Sorcery\n\
         Oracle:Search your library for a Plains card. Threshold — If there are seven or more cards in your graveyard, instead search your library for up to three Plains cards.\n\
         A:SP$ ChangeZone | Origin$ Library | Destination$ Battlefield | ChangeType$ Land.Basic | Tapped$ True | ChangeNum$ X\n\
         SVar:X:Count$Threshold.3.1",
    );
    assert!(
        thresh_search.abilities[0].contains("Condition::GraveyardCountAtLeast(7)")
            && thresh_search.abilities[0].contains(
                "then: &[Effect::SearchLibrary { filter: &SEARCH1, finds: &[Find::BATTLEFIELD_TAPPED, Find::BATTLEFIELD_TAPPED, Find::BATTLEFIELD_TAPPED], optional: true }]"
            )
            && thresh_search.abilities[0].contains(
                "otherwise: &[Effect::SearchLibrary { filter: &SEARCH1, finds: &[Find::BATTLEFIELD_TAPPED], optional: false }]"
            ),
        "{}",
        thresh_search.abilities[0]
    );

    // #349/#350 guard: ChooseMove::Exile must refuse cards reading ExiledWith/ExiledWithSource.
    assert!(refused(
        "Name:UnlinkedExileNewt\nManaCost:1 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigEx\n\
         SVar:TrigEx:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | ChangeType$ Land.YouCtrl | Hidden$ True | Mandatory$ True\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | Execute$ TrigRet\n\
         SVar:TrigRet:DB$ ChangeZoneAll | ChangeType$ Card.ExiledWithSource | Origin$ Exile | Destination$ Battlefield"
    ));
}

#[test]
fn wave12c_pass2_effect_statics_defender_land_plays_and_colors() {
    let wall_march = read(
        "Name:MarchingWall\nManaCost:1 W\nTypes:Creature Wall\nPT:0/4\nK:Defender\n\
         A:AB$ Effect | Cost$ 1 W | StaticAbilities$ CanAtk\n\
         SVar:CanAtk:Mode$ CanAttackDefender | ValidCard$ Card.EffectSource",
    );
    assert!(
        wall_march.abilities[0].contains("Modifier::AttacksDespiteDefender"),
        "{}",
        wall_march.abilities[0]
    );

    let extra_land = read(
        "Name:ExplorePath\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ Effect | StaticAbilities$ LandDrop | SubAbility$ DBDraw\n\
         SVar:LandDrop:Mode$ Continuous | Affected$ You | AdjustLandPlays$ 1\n\
         SVar:DBDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        extra_land.abilities[0].contains("Modifier::ExtraLandDrops(1)"),
        "{}",
        extra_land.abilities[0]
    );

    let color_and_type = read(
        "Name:GoblinTouch\nManaCost:G\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | StaticAbilities$ ST\n\
         SVar:ST:Mode$ Continuous | Affected$ Card.IsRemembered | AddType$ Goblin | SetColor$ Green",
    );
    assert!(
        color_and_type.abilities[0].contains("Modifier::AddSubtype(subtypes::creature::GOBLIN)")
            && color_and_type.abilities[0]
                .contains("Modifier::SetColor(ColorSet::from_slice(&[Color::Green]))"),
        "{}",
        color_and_type.abilities[0]
    );

    let multi_fog = read(
        "Name:TwinTruce\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 2 | RememberObjects$ Targeted | ReplacementEffects$ R1\n\
         SVar:R1:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidSource$ Card.IsRemembered",
    );
    assert!(
        multi_fog.abilities[0]
            .contains("TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)")
            && multi_fog.abilities[0].contains("Modifier::PreventDamageFromIt"),
        "{}",
        multi_fog.abilities[0]
    );
}

#[test]
fn wave13c_fix_374_permanent_spell_cast_and_token_copy_guard() {
    // #374 CR 110.4b: `Permanent.<Subtype>` on SpellCast keeps the permanent
    // type union so Kindred Instant/Sorcery spells cannot falsely match.
    let echo_mage = read(
        "Name:EchoWizard\nManaCost:3 U U\nTypes:Creature Wizard\nPT:4/4\n\
         T:Mode$ SpellCast | ValidCard$ Permanent.Wizard,Permanent.Goblin | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigCopy\n\
         SVar:TrigCopy:DB$ CopySpellAbility | Defined$ TriggeredSpellAbility",
    );
    assert!(
        echo_mage
            .statics
            .contains("TypeSet::ARTIFACT.union(TypeSet::BATTLE)")
            && echo_mage.statics.contains("subtypes::creature::WIZARD")
            && echo_mage.statics.contains("subtypes::creature::GOBLIN"),
        "{}\n{}",
        echo_mage.statics,
        echo_mage.abilities[0]
    );

    // #374 CR 111.10/111.13: a cast trigger whose Oracle creates a token copy
    // directly on the battlefield is no copy of a spell. Read is the printed
    // exception; the same line without it says something no card prints.
    let cast_double = |sentence: &str| {
        format!(
            "Name:TokenCastDouble\nManaCost:3 U\nTypes:Legendary Creature\nPT:2/2\n\
             T:Mode$ SpellCast | ValidCard$ Card.Self | Execute$ TrigCopy\n\
             SVar:TrigCopy:DB$ CopySpellAbility | Defined$ TriggeredSpellAbility | NonLegendary$ True\n\
             Oracle:When you cast this spell, {sentence}."
        )
    };
    let made = read(&cast_double(
        "create a token that's a copy of it, except it isn't legendary",
    ));
    assert!(
        made.abilities[0].contains("Effect::CreateTokenCopy { target: TargetSpec::EventObject,")
            && made.abilities[0].contains("CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)")
            && !made.abilities[0].contains("CopySpellOrAbility"),
        "{}",
        made.abilities[0]
    );
    assert!(refused(&cast_double("create a token that's a copy of it")));
    // A real spell-copying card that also has another token-copying sentence stays allowed.
    let real_copy = read(
        "Name:DualMirror\nManaCost:2 U R\nTypes:Instant\n\
         A:SP$ CopySpellAbility | TargetType$ Spell | ValidTgts$ Instant,Sorcery | MayChooseTarget$ True\n\
         Oracle:Copy target instant or sorcery spell. You may choose new targets for the copy. (Other cards may create a token that's a copy.)",
    );
    assert!(
        real_copy.abilities[0].contains("Effect::CopyTargetSpell"),
        "{}",
        real_copy.abilities[0]
    );
}

#[test]
fn wave13c_wave6b_plotted_trigger_and_plot_effects() {
    let exile_plot_trig = read(
        "Name:PlottedBrawler\nManaCost:1 G\nTypes:Creature\nPT:3/2\n\
         T:Mode$ BecomesPlotted | ValidCard$ Card.Self | TriggerZones$ Exile | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | ValidTgts$ Creature | NumAtt$ +2 | NumDef$ +2",
    );
    assert!(
        exile_plot_trig.abilities[0]
            .contains("Trigger::Plotted { who: PlayerRel::EachPlayer, filter: &Filter::This }")
            && exile_plot_trig.abilities[0].contains("zone = TriggerZone::Exile"),
        "{}",
        exile_plot_trig.abilities[0]
    );

    let plot_spell = read(
        "Name:PlotBird\nManaCost:1 W W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigEx\n\
         SVar:TrigEx:DB$ ChangeZone | TargetType$ Spell | ValidTgts$ Card | TgtZone$ Stack | Origin$ Stack | Destination$ Exile | RememberChanged$ True | SubAbility$ DBPlot\n\
         SVar:DBPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        plot_spell.abilities[0]
            .contains("Effect::Plot { target: TargetSpec::Spell(&Filter::Any) }"),
        "{}",
        plot_spell.abilities[0]
    );

    let plot_top = read(
        "Name:TopPlotter\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Defined$ TopOfLibrary | Origin$ Library | Destination$ Exile | RememberChanged$ True | SubAbility$ DBPlot\n\
         SVar:DBPlot:DB$ AlterAttribute | Defined$ Remembered | Attributes$ Plotted | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        plot_top.abilities[0]
            .contains("Effect::PlotTop { who: PlayerRel::You, count: Amount::Fixed(1) }"),
        "{}",
        plot_top.abilities[0]
    );
}

#[test]
fn counter_land_targeting_spell_or_ability_destroys_only_ability_source() {
    let script = "Name:LandAnswer\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell,Activated,Triggered | ValidTgts$ Card.OppCtrl | DestroyPermanent$ True | TargetValidTargeting$ Land.YouCtrl+inRealZoneBattlefield | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | NumCards$ 2";
    let body = read(script);
    let ability = &body.abilities[0];
    assert!(
        ability.contains("Effect::CounterTargetSpellOrAbility")
            && ability.contains("Effect::DestroyCounteredAbilitySource")
            && ability.contains("Effect::draw(2)"),
        "{ability}"
    );
    assert!(
        body.statics
            .contains("Filter::TargetsYouControl(&Filter::LAND)")
            && body.statics.contains("Filter::ControlledByOpponent"),
        "{}",
        body.statics
    );
    assert!(refused(&script.replace(
        "Land.YouCtrl+inRealZoneBattlefield",
        "Creature.YouCtrl+inRealZoneBattlefield"
    )));
    assert!(refused(&script.replace(
        "DestroyPermanent$ True",
        "DestroyPermanent$ Sometimes"
    )));
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave13c_stack_zone_change_counter_abilities_and_deal_damage() {
    let bounce_spell = read(
        "Name:DelayBounce\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Card | TgtZone$ Stack | Origin$ Stack | Destination$ Hand | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        bounce_spell.abilities[0].contains("Effect::bounce(TargetSpec::Spell(&Filter::Any))"),
        "{}",
        bounce_spell.abilities[0]
    );

    let stifle = read(
        "Name:HushAbility\nManaCost:U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Activated,Triggered | ValidTgts$ Card,Emblem",
    );
    assert!(
        stifle.abilities[0].contains("Effect::CounterTargetAbility")
            && stifle.abilities[0].contains("TargetSpec::AbilityOnStack(&Filter::Any)"),
        "{}",
        stifle.abilities[0]
    );

    let disallow = read(
        "Name:BlanketNo\nManaCost:1 U U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell,Activated,Triggered | ValidTgts$ Card,Emblem",
    );
    assert!(
        disallow.abilities[0].contains("Effect::CounterTargetSpellOrAbility")
            && disallow.abilities[0].contains("TargetSpec::SpellOrAbility(&Filter::Any)"),
        "{}",
        disallow.abilities[0]
    );

    let stack_or_perm_bounce = read(
        "Name:SpellOrCreatureBounce\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Creature,Card.inZoneStack | TgtZone$ Stack,Battlefield | Origin$ Battlefield,Stack | Destination$ Hand",
    );
    assert!(
        stack_or_perm_bounce.abilities[0]
            .contains("Effect::bounce(TargetSpec::StackOrBattlefield("),
        "{}",
        stack_or_perm_bounce.abilities[0]
    );
    assert!(refused(
        "Name:RestrictedStackBounce\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ ChangeZone | ValidTgts$ Permanent,Instant.inZoneStack | TgtZone$ Stack,Battlefield | Origin$ Battlefield,Stack | Destination$ Hand"
    ));

    let bite_pw = read(
        "Name:BiteDownTest\nManaCost:1 G\nTypes:Instant\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ DBDmg\n\
         SVar:DBDmg:DB$ DealDamage | ValidTgts$ Creature,Planeswalker | DamageSource$ ParentTarget | NumDmg$ X\n\
         SVar:X:ParentTargeted$CardPower",
    );
    assert!(
        bite_pw.abilities[0].contains(
            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::Second }"
        ) && bite_pw.abilities[0].contains("Filter::CREATURE_OR_PLANESWALKER"),
        "{}",
        bite_pw.abilities[0]
    );

    let self_punch = read(
        "Name:TauntWall\nManaCost:2 R\nTypes:Creature\nPT:1/5\n\
         A:AB$ DealDamage | Cost$ T | ValidTgts$ Creature | Defined$ Self | DamageSource$ Targeted | NumDmg$ X\n\
         SVar:X:Targeted$CardPower",
    );
    assert!(
        self_punch.abilities[0].contains(
            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::This }"
        ),
        "{}",
        self_punch.abilities[0]
    );

    let burn_then_destroy = read(
        "Name:BurnAndBreak\nManaCost:2 R W\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ 2 | SubAbility$ DBKill\n\
         SVar:DBKill:DB$ Destroy | ValidTgts$ Artifact",
    );
    assert!(
        burn_then_destroy.abilities[0].contains(
            "Effect::DestroyTargetSlots { targets: &[TargetSlot::Second], no_regen: false }"
        ),
        "{}",
        burn_then_destroy.abilities[0]
    );

    let brainstorm_like = read(
        "Name:MindSurge\nManaCost:U\nTypes:Instant\n\
         A:SP$ Draw | NumCards$ 3 | SubAbility$ DBPutBack\n\
         SVar:DBPutBack:DB$ ChangeZone | Origin$ Hand | Destination$ Library | ChangeNum$ 2 | Mandatory$ True | Reorder$ True",
    );
    assert!(
        brainstorm_like.abilities[0].contains("Effect::PutFromHandOnTop { count: 2 }"),
        "{}",
        brainstorm_like.abilities[0]
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave14c_connive_explore_discover_set_life_and_magecraft() {
    let self_connive = read(
        "Name:VaultScout\nManaCost:1 U\nTypes:Creature\nPT:1/3\n\
         A:AB$ Connive | Cost$ 2",
    );
    assert!(
        self_connive.abilities[0].contains("Effect::Connive { amount: Amount::Fixed(1) }"),
        "{}",
        self_connive.abilities[0]
    );

    let tgt_connive = read(
        "Name:SchemeTactician\nManaCost:2 U\nTypes:Instant\n\
         A:SP$ Connive | ValidTgts$ Creature.YouCtrl | TargetMin$ 0 | TargetMax$ 1 | ConniveNum$ X\n\
         SVar:X:Count$Valid Creature.YouCtrl",
    );
    assert!(
        tgt_connive.abilities[0].contains("Effect::Connive { amount: Amount::CountOf {")
            && tgt_connive.abilities[0].contains("TargetReq::up_to_one("),
        "{}",
        tgt_connive.abilities[0]
    );

    // Connive cannot aim at Self when the chain already targets another object,
    // nor at arbitrary non-target subjects.
    assert!(refused(
        "Name:BadConniveOther\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         A:AB$ Tap | Cost$ T | ValidTgts$ Creature | SubAbility$ DBC\n\
         SVar:DBC:DB$ Connive | Defined$ Self"
    ));
    assert!(refused(
        "Name:BadConniveConvoked\nManaCost:2 B\nTypes:Instant\n\
         A:SP$ Connive | Defined$ Convoked"
    ));

    let double_explore = read(
        "Name:DeepRanger\nManaCost:1 G G\nTypes:Creature\nPT:2/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ex\n\
         SVar:Ex:DB$ Explore | Num$ 2",
    );
    assert_eq!(
        double_explore.abilities[0]
            .matches("Effect::Explore { target: TargetSpec::ThisObject }")
            .count(),
        2,
        "{}",
        double_explore.abilities[0]
    );

    let etb_explore = read(
        "Name:DiscoveryPath\nManaCost:3 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ Ex\n\
         SVar:Ex:DB$ Explore | Defined$ TriggeredCardLKICopy",
    );
    assert!(
        etb_explore.abilities[0].contains("Effect::Explore { target: TargetSpec::EventObject }"),
        "{}",
        etb_explore.abilities[0]
    );
    assert!(refused(
        "Name:BadExploreAll\nManaCost:2 G U\nTypes:Creature\nPT:3/3\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Ex\n\
         SVar:Ex:DB$ Explore | Defined$ Valid Creature.YouCtrl"
    ));

    let disc_fixed = read(
        "Name:CaveRelic\nManaCost:4 R\nTypes:Sorcery\n\
         A:SP$ Discover | Num$ 4",
    );
    assert!(
        disc_fixed.abilities[0].contains("Effect::Discover { mana_value: 4 }"),
        "{}",
        disc_fixed.abilities[0]
    );
    let disc_dyn = read(
        "Name:ScaledDiscovery\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ Discover | Num$ X\n\
         SVar:X:Count$xPaid",
    );
    assert!(
        disc_dyn.abilities[0].contains("Effect::DiscoverAmount { mana_value: Amount::X }"),
        "{}",
        disc_dyn.abilities[0]
    );
    assert!(refused(
        "Name:BadOtherDiscover\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ Discover | Defined$ TargetedOwner | Num$ 3"
    ));

    let set_life = read(
        "Name:LifeSetter\nManaCost:3 W B\nTypes:Sorcery\n\
         A:SP$ SetLife | ValidTgts$ Opponent | TargetMin$ 0 | TargetMax$ 1 | LifeAmount$ 10",
    );
    assert!(
        set_life.abilities[0]
            .contains("Effect::SetLifeTotal { who: PlayerRel::Chosen, amount: Amount::Fixed(10) }")
            && set_life.abilities[0].contains("TargetReq::up_to_one(TargetSpec::AnyOpponent)"),
        "{}",
        set_life.abilities[0]
    );
    assert!(refused(
        "Name:BadRedistribute\nManaCost:4 W W\nTypes:Sorcery\n\
         A:SP$ SetLife | PlayerChoices$ Player | ChoiceAmount$ Any | Redistribute$ True"
    ));

    let magecraft = read(
        "Name:SpellScholar\nManaCost:2 U U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ SpellCastOrCopy | ValidCard$ Instant,Sorcery | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        magecraft.abilities[0].contains("Trigger::SpellCastOrCopied(&TRIGGER1)")
            && magecraft.statics.contains("TypeSet::INSTANT")
            && magecraft.statics.contains("TypeSet::SORCERY"),
        "{}\n{}",
        magecraft.statics,
        magecraft.abilities[0]
    );
    assert!(refused(
        "Name:BadZonelessMagecraft\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ SpellCastOrCopy | ValidCard$ Instant,Sorcery | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1"
    ));
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave14c_pass_e7_self_return_modal_second_targets_and_flashback() {
    // Pass E7 fix: omitted GainControl$ respects Oracle ("under its owner's control" vs not).
    let front_owner = read(
        "Name:KnightDominant\nManaCost:3 W\nTypes:Creature\nPT:3/3\n\
         A:AB$ ChangeZone | Cost$ 4 W T | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ DBRet\n\
         SVar:DBRet:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield | Transformed$ True | SubAbility$ DBCln\n\
         SVar:DBCln:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:{4}{W}, {T}: Exile KnightDominant, then return it to the battlefield transformed under its owner's control.",
    );
    assert!(
        front_owner.abilities[0]
            .contains("Effect::ExileSelfReturnAsFace { face: 1, owner_control: true }"),
        "{}",
        front_owner.abilities[0]
    );
    let back_front_up = read(
        "Name:WardenSaga\nManaCost:no cost\nTypes:Enchantment Creature Saga\nPT:5/5\n\
         K:Chapter:1:DBEx\n\
         SVar:DBEx:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True | SubAbility$ DBRet\n\
         SVar:DBRet:DB$ ChangeZone | Defined$ Remembered | Origin$ Exile | Destination$ Battlefield | SubAbility$ DBCln\n\
         SVar:DBCln:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:I — Exile WardenSaga, then return it to the battlefield (front face up).",
    );
    assert!(
        back_front_up.abilities[0]
            .contains("Effect::ExileSelfReturnAsFace { face: 0, owner_control: false }"),
        "{}",
        back_front_up.abilities[0]
    );

    // Wave 6a: ModalTriggered and ModalActivated carrying SpellMode::second_targets.
    let modal_trig = read(
        "Name:ModalBiter\nManaCost:3 G\nTypes:Creature\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigC\n\
         SVar:TrigC:DB$ Charm | Choices$ M1,M2\n\
         SVar:M1:DB$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ M1Fight\n\
         SVar:M1Fight:DB$ Fight | Defined$ ParentTarget | ValidTgts$ Creature.OppCtrl\n\
         SVar:M2:DB$ GainLife | LifeAmount$ 3",
    );
    assert!(
        modal_trig.abilities[0].contains("modal_triggered!(")
            && modal_trig.abilities[0].contains("second_targets = Some("),
        "{}",
        modal_trig.abilities[0]
    );
    let modal_act = read(
        "Name:ModalTool\nManaCost:2\nTypes:Artifact\n\
         A:AB$ Charm | Cost$ T | Choices$ M1,M2\n\
         SVar:M1:DB$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ M1Fight\n\
         SVar:M1Fight:DB$ Fight | Defined$ ParentTarget | ValidTgts$ Creature.OppCtrl\n\
         SVar:M2:DB$ Draw | NumCards$ 1",
    );
    assert!(
        modal_act.abilities[0].contains("modal_activated!(")
            && modal_act.abilities[0].contains("second_targets = Some("),
        "{}",
        modal_act.abilities[0]
    );

    // Targeted & mass graveyard Flashback + follow-up PumpAll + Protection pump.
    let snap = read(
        "Name:SnapMage\nManaCost:1 U\nTypes:Creature\nPT:2/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigFB\n\
         SVar:TrigFB:DB$ Pump | ValidTgts$ Instant.YouCtrl,Sorcery.YouCtrl | TgtZone$ Graveyard | PumpZone$ Graveyard | KW$ Flashback",
    );
    assert!(
        snap.abilities[0].contains("Effect::GrantFlashback")
            && snap.abilities[0].contains("TargetSpec::CardInGraveyard("),
        "{}",
        snap.abilities[0]
    );
    let past_flames = read(
        "Name:FlameRecall\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ PumpAll | ValidCards$ Instant.YouCtrl,Sorcery.YouCtrl | PumpZone$ Graveyard | KW$ Flashback",
    );
    assert!(
        past_flames.abilities[0].contains("Modifier::GrantsFlashback")
            && past_flames.statics.contains("Filter::OwnedByYou")
            && past_flames
                .statics
                .contains("Filter::InZone(ZoneRef::Graveyard)"),
        "{}\n{}",
        past_flames.statics,
        past_flames.abilities[0]
    );
    let barge_like = read(
        "Name:ChargePush\nManaCost:R\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature.attacking | NumAtt$ +2 | NumDef$ +2 | SubAbility$ DBAll\n\
         SVar:DBAll:DB$ PumpAll | ValidCards$ Creature.attacking | KW$ Trample",
    );
    assert!(
        barge_like.abilities[0].contains("Effect::PumpFilter {"),
        "{}",
        barge_like.abilities[0]
    );
    let prot_pump = read(
        "Name:VeilStride\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature.YouCtrl | KW$ Protection:Creature.OppCtrl:creatures your opponents control | SubAbility$ DBUntap\n\
         SVar:DBUntap:DB$ Untap | Defined$ ParentTarget",
    );
    assert!(
        prot_pump.abilities[0].contains("Modifier::ProtectionFrom(&Filter::OPPONENT_CREATURE)")
            && prot_pump.abilities[0].contains("Effect::UntapTarget"),
        "{}",
        prot_pump.abilities[0]
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave14c_counter_types_and_wave6c_effect_modifiers() {
    let renew = read(
        "Name:RenewChamp\nManaCost:2 G\nTypes:Creature\nPT:3/3\n\
         A:AB$ PutCounter | Cost$ 1 G ExileFromGrave<1/CARDNAME> | ActivationZone$ Graveyard | ValidTgts$ Creature | CounterTypes$ P1P1,P1P1,Lifelink | CounterNum$ 1 | SorcerySpeed$ True",
    );
    assert!(
        renew.abilities[0]
            .contains("Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::Fixed(2) }")
            && renew.abilities[0].contains(
                "Effect::AddCounter { kind: CounterKind::Lifelink, amount: Amount::Fixed(1) }"
            ),
        "{}",
        renew.abilities[0]
    );
    assert!(refused(
        "Name:BadListCounter\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ PutCounter | ValidTgts$ Creature | CounterTypes$ P1P1,ChosenFromList | TypeList$ Flying,Lifelink"
    ));
    let trample_counter = read(
        "Name:TrampleKindCounter\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ PutCounter | ValidTgts$ Creature | CounterTypes$ P1P1,Trample | CounterNum$ 1",
    );
    assert!(
        trample_counter.abilities[0]
            .contains("Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::Fixed(1) }")
            && trample_counter.abilities[0].contains(
                "Effect::AddCounter { kind: CounterKind::Trample, amount: Amount::Fixed(1) }"
            ),
        "{}",
        trample_counter.abilities[0]
    );
    assert!(refused(
        "Name:UnmodeledKindCounter\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ PutCounter | ValidTgts$ Creature | CounterTypes$ P1P1,UNASSIGNED_XYZ | CounterNum$ 1"
    ));

    let max_block = read(
        "Name:SingleBlockerSpell\nManaCost:1 G\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | StaticAbilities$ STMax\n\
         SVar:STMax:Mode$ MinMaxBlocker | ValidCard$ Card.IsRemembered | Max$ 1",
    );
    assert!(
        max_block.abilities[0].contains("Modifier::MaxBlockers(1)"),
        "{}",
        max_block.abilities[0]
    );

    let noncombat_shield = read(
        "Name:NoncombatShield\nManaCost:1 W\nTypes:Instant\n\
         A:SP$ Effect | ReplacementEffects$ RPrev\n\
         SVar:RPrev:Event$ DamageDone | ValidTarget$ You,Creature.YouCtrl | IsCombat$ False | Prevent$ True",
    );
    assert!(
        noncombat_shield.abilities[0].contains(
            "Modifier::PreventNoncombatDamageToPlayers { who: PlayerRel::You, from: &Filter::Any }"
        ) && noncombat_shield.abilities[0]
            .contains("Modifier::PreventNoncombatDamageFrom(&Filter::Any)"),
        "{}",
        noncombat_shield.abilities[0]
    );

    let doubler = read(
        "Name:FlameQuest\nManaCost:R\nTypes:Enchantment\n\
         A:AB$ Effect | Cost$ Sac<1/CARDNAME> | ReplacementEffects$ DmgEv\n\
         SVar:DmgEv:Event$ DamageDone | ValidSource$ Card.YouCtrl,Emblem.YouCtrl | ValidTarget$ Permanent,Player | ReplaceWith$ Dmg2\n\
         SVar:Dmg2:DB$ ReplaceEffect | VarName$ DamageAmount | VarValue$ ReplaceCount$DamageAmount/Times.2",
    );
    assert!(
        doubler.abilities[0].contains(
            "Modifier::MultiplyDamageFrom { sources: &Filter::ControlledByYou, factor: 2, combat_only: false, noncombat_only: false, recipients: DamageRecipients::Any }"
        ),
        "{}",
        doubler.abilities[0]
    );

    let adder = read(
        "Name:HeatBoost\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ Effect | ReplacementEffects$ DmgEv\n\
         SVar:DmgEv:Event$ DamageDone | ValidSource$ Card.YouCtrl | ValidTarget$ Player.Opponent,Permanent.OppCtrl | IsCombat$ False | ReplaceWith$ DmgPlus\n\
         SVar:DmgPlus:DB$ ReplaceEffect | VarName$ DamageAmount | VarValue$ ReplaceCount$DamageAmount/Plus.2",
    );
    assert!(
        adder.abilities[0].contains(
            "Modifier::AddDamageFrom { sources: &Filter::ControlledByYou, extra: 2, combat_only: false, noncombat_only: true, recipients: DamageRecipients::PlayersOrTheirPermanents(PlayerRel::EachOpponent) }"
        ),
        "{}",
        adder.abilities[0]
    );

    // MultiplyDamageFrom does not bind ValidSource$ Creature.IsRemembered via ObjectIs.
    assert!(refused(
        "Name:BadSourceRememberedMul\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | ReplacementEffects$ DmgEv\n\
         SVar:DmgEv:Event$ DamageDone | ValidSource$ Creature.IsRemembered | ValidTarget$ Player.Opponent | IsCombat$ True | ReplaceWith$ Dmg3\n\
         SVar:Dmg3:DB$ ReplaceEffect | VarName$ DamageAmount | VarValue$ ReplaceCount$DamageAmount/Times.3"
    ));
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave15c_chooser_dont_control_linked_exile_gift_and_trigger_counts() {
    // #421: no `Chooser$` beside a single `DefinedPlayer$` -> that player chooses.
    let curse = read(
        "Name:GraveRot\nManaCost:3 B\nTypes:Enchantment Aura Curse\nK:Enchant:Player\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player.EnchantedBy | TriggerZones$ Battlefield | Execute$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Graveyard | Destination$ Exile | DefinedPlayer$ EnchantedPlayer | ChangeType$ Card | ChangeNum$ 2 | Hidden$ True | Mandatory$ True",
    );
    let ability = curse
        .abilities
        .iter()
        .find(|a| a.contains("Effect::ChooseCard"))
        .expect("graveyard choice");
    assert!(
        ability.contains("chooser: PlayerRel::EnchantedPlayer")
            && ability.contains("ChooseZone::Graveyard(PlayerRel::EnchantedPlayer)"),
        "{ability}"
    );

    // #425: "you don't control" keeps its negation on stack targets.
    let dont_control = read(
        "Name:AbilityHusher\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         A:AB$ Counter | Cost$ T | TargetType$ Activated.YouDontCtrl,Triggered.YouDontCtrl | ValidTgts$ Card",
    );
    assert!(
        dont_control.abilities[0].contains("Effect::CounterTargetAbility")
            && dont_control.abilities[0].contains("TargetSpec::AbilityOnStack(&TARGET")
            && dont_control
                .statics
                .contains("Filter::Not(&Filter::ControlledByYou)")
            && !dont_control.abilities[0].contains("ControlledByOpponent"),
        "{}\n{}",
        dont_control.statics,
        dont_control.abilities[0]
    );
    let opp_spell = read(
        "Name:SpellHusher\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell.OppCtrl | ValidTgts$ Card",
    );
    assert!(
        opp_spell.abilities[0].contains("TargetSpec::Spell(&Filter::ControlledByOpponent)")
            && opp_spell.abilities[0].contains("Effect::CounterTargetSpell"),
        "{}",
        opp_spell.abilities[0]
    );
    assert!(refused(
        "Name:MixedHusher\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Counter | TargetType$ Spell.OppCtrl,Activated | ValidTgts$ Card"
    ));

    // Wave 7a ChooseMove::ExileLinked: the only reader is the leave-the-battlefield return.
    let linked = read(
        "Name:LandBorrower\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ex\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | Execute$ Ret\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | Hidden$ True | Mandatory$ True | ChangeType$ Land.YouCtrl\n\
         SVar:Ret:DB$ ChangeZone | Defined$ ExiledWith | Origin$ Exile | Destination$ Battlefield",
    );
    assert!(
        linked.abilities[0].contains("movement: ChooseMove::ExileLinked")
            && linked.abilities[1].contains("Effect::ReturnLinkedToBattlefield"),
        "{}\n{}",
        linked.abilities[0],
        linked.abilities[1]
    );
    assert!(refused(
        "Name:LandCounter\nManaCost:1 U\nTypes:Creature\nPT:1/1\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Battlefield | Destination$ Exile | Hidden$ True | Mandatory$ True | ChangeType$ Land.YouCtrl\n\
         S:Mode$ Continuous | Affected$ Card.Self | AddPower$ X\n\
         SVar:X:Count$ValidExile Card.ExiledWithSource"
    ));

    // Wave 7a gift observer.
    let gift = read(
        "Name:GiftWatcher\nManaCost:1 W\nTypes:Creature\nPT:1/2\n\
         T:Mode$ GiveGift | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        gift.abilities[0].contains("Trigger::GaveGift(PlayerRel::You)"),
        "{}",
        gift.abilities[0]
    );

    // `Phase` trigger `CheckSVar$` over a counted `Count$…` SVar.
    let counted = read(
        "Name:EndStepCounter\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ X | SVarCompare$ GE3 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:X:Count$Valid Creature.YouCtrl",
    );
    assert!(
        counted.abilities[0].contains("condition = Some(Condition::"),
        "{}",
        counted.abilities[0]
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave15c_effect_delayed_triggers_emblems_and_gift_clauses() {
    // Unbound turn-long delayed trigger via `SP$ Effect | Triggers$`.
    let life_punish = read(
        "Name:BitterRemedy\nManaCost:B B\nTypes:Instant\n\
         A:SP$ Effect | Triggers$ GainTrig\n\
         SVar:GainTrig:Mode$ LifeGained | ValidPlayer$ Player | TriggerZones$ Command | Execute$ LoseIt\n\
         SVar:LoseIt:DB$ LoseLife | Defined$ TriggeredPlayer | LifeAmount$ X\n\
         SVar:X:TriggerCount$LifeAmount/Times.2",
    );
    assert!(
        life_punish.abilities[0].contains("Effect::RegisterDelayedTrigger")
            && life_punish.abilities[0].contains("Trigger::GainsLife(PlayerRel::EachPlayer)")
            && life_punish.abilities[0].contains("DelayedDuration::ThisTurn")
            && life_punish.abilities[0].contains("Amount::Times"),
        "{}",
        life_punish.abilities[0]
    );

    // Watched dies trigger via `AB$ Effect | RememberObjects$ Targeted | ForgetOnMoved$ Graveyard`.
    let guardian = read(
        "Name:GraveGuardian\nManaCost:G W\nTypes:Creature\nPT:2/2\n\
         A:AB$ Effect | Cost$ Sac<1/CARDNAME> | ValidTgts$ Creature | Triggers$ DieTrig | ForgetOnMoved$ Graveyard | RememberObjects$ Targeted\n\
         SVar:DieTrig:Mode$ ChangesZone | ValidCard$ Creature.IsRemembered+YouOwn | Origin$ Battlefield | Destination$ Graveyard | Execute$ Back\n\
         SVar:Back:DB$ ChangeZone | Defined$ Remembered | Origin$ Graveyard | Destination$ Battlefield",
    );
    assert!(
        guardian.abilities[0].contains("Effect::RegisterDelayedTrigger")
            && guardian.abilities[0].contains("watch: TriggerRemember::FirstTarget")
            && guardian.abilities[0].contains("remember: TriggerRemember::None")
            && guardian.abilities[0].contains("Effect::GraveyardToBattlefield"),
        "{}",
        guardian.abilities[0]
    );

    // Emblem with static + triggered abilities -> `Effect::CreateEmblem`.
    let emblem = read(
        "Name:SageSpell\nManaCost:3 U U\nTypes:Sorcery\n\
         A:SP$ Effect | Name$ Emblem — SageSpell | StaticAbilities$ NoMax | Triggers$ CastDraw | Duration$ Permanent\n\
         SVar:NoMax:Mode$ Continuous | Affected$ You | SetMaxHandSize$ Unlimited | EffectZone$ Command\n\
         SVar:CastDraw:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You | TriggerZones$ Command | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        emblem.abilities[0].contains("Effect::CreateEmblem { abilities: &[")
            && emblem.abilities[0].contains("Modifier::NoMaxHandSize")
            && emblem.abilities[0].contains("Trigger::SpellCast(&Filter::ControlledByYou)"),
        "{}",
        emblem.abilities[0]
    );
    // Planeswalker emblem ultimate (`Planeswalker$ True | Ultimate$ True`) lowers to `loyalty!`.
    let loyalty_emblem = read(
        "Name:LoyaltyEmblem\nManaCost:3 U\nTypes:Legendary Planeswalker\nLoyalty:4\n\
         A:AB$ Effect | Cost$ SubCounter<7/LOYALTY> | Planeswalker$ True | Ultimate$ True | Name$ Emblem — LoyaltyEmblem | StaticAbilities$ NoMax | Duration$ Permanent\n\
         SVar:NoMax:Mode$ Continuous | Affected$ You | SetMaxHandSize$ Unlimited | EffectZone$ Command",
    );
    assert!(
        loyalty_emblem.abilities[0].starts_with("loyalty!(-7, &[Effect::CreateEmblem {")
            && loyalty_emblem.abilities[0].contains("Modifier::NoMaxHandSize"),
        "{}",
        loyalty_emblem.abilities[0]
    );
    // Negative boundaries: non-loyalty counter on `Planeswalker$ True`, opponent emblem, and Alchemy boon stay refused.
    assert!(refused(
        "Name:BadLoyaltyCost\nManaCost:3 U\nTypes:Legendary Planeswalker\nLoyalty:4\n\
         A:AB$ Effect | Cost$ AddCounter<2/P1P1> | Planeswalker$ True | Name$ Emblem — BadLoyaltyCost | StaticAbilities$ NoMax | Duration$ Permanent\n\
         SVar:NoMax:Mode$ Continuous | Affected$ You | SetMaxHandSize$ Unlimited | EffectZone$ Command"
    ));
    assert!(refused(
        "Name:OppEmblem\nManaCost:3 R\nTypes:Legendary Planeswalker\nLoyalty:4\n\
         A:AB$ Effect | Cost$ SubCounter<6/LOYALTY> | Planeswalker$ True | EffectOwner$ Player.Opponent | Name$ Emblem — OppEmblem | Triggers$ T | Duration$ Permanent\n\
         SVar:T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Command | Execute$ L\n\
         SVar:L:DB$ LoseLife | Defined$ You | LifeAmount$ 1"
    ));
    assert!(refused(
        "Name:BoonSpell\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ Effect | Boon$ True | Duration$ Permanent | Triggers$ T\n\
         SVar:T:Mode$ SpellCast | ValidCard$ Creature | ValidActivatingPlayer$ You | TriggerZones$ Command | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1"
    ));

    // Wave 7a Gift chain conditions & ETB trigger.
    let gift_spell = read(
        "Name:GiftBolt\nManaCost:1 R\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ X | SubAbility$ Extra\n\
         SVar:Extra:DB$ Draw | Defined$ You | NumCards$ 1 | ConditionZone$ Stack | ConditionPresent$ Card.Self+PromisedGift | ConditionCompare$ EQ1\n\
         SVar:X:Count$PromisedGift.3.2",
    );
    assert!(
        gift_spell.abilities[0].contains("Condition::GiftWasPromised")
            && gift_spell.abilities[0].contains("Amount::Fixed(3)")
            && gift_spell.abilities[0].contains("Amount::Fixed(2)"),
        "{}",
        gift_spell.abilities[0]
    );
    let gift_etb = read(
        "Name:GiftBear\nManaCost:2 G\nTypes:Creature\nPT:3/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self+PromisedGift | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        gift_etb.abilities[0].contains("Trigger::ETB")
            && gift_etb.abilities[0].contains("condition = Some(Condition::GiftWasPromised)"),
        "{}",
        gift_etb.abilities[0]
    );

    // #420 honest-stub guard: "sacrifices another" beside `TargetedController` stays refused.
    assert!(refused(
        "Name:OtherLandEater\nManaCost:3 G G\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Land | SubAbility$ Sac\n\
         SVar:Sac:DB$ Sacrifice | Defined$ TargetedController | SacValid$ Land\n\
         Oracle:Destroy target land. Its controller sacrifices another land."
    ));
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave15c_phase_svars_change_zone_pump_hidden_sacrifice_n_and_coin_wins() {
    // Phase trigger `CheckSVar$` for creatures entered this turn & instant/sorcery cast.
    let entered_trig = read(
        "Name:ArrivalWatch\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ E | SVarCompare$ GE2 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:E:Count$ThisTurnEntered_Battlefield_Creature.YouCtrl",
    );
    assert!(
        entered_trig.abilities[0].contains(
            "Condition::AmountAtLeast(Amount::CreaturesEnteredUnderYourControlThisTurn, 2)"
        ),
        "{}",
        entered_trig.abilities[0]
    );
    let cast_trig = read(
        "Name:SpellWatch\nManaCost:1 U\nTypes:Creature\nPT:1/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ C | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:C:Count$ThisTurnCast_Instant.YouCtrl,Sorcery.YouCtrl",
    );
    assert!(
        cast_trig.abilities[0].contains("Condition::CastInstantOrSorceryThisTurn"),
        "{}",
        cast_trig.abilities[0]
    );
    // Count >= 3 lowers via Wave 15a `Amount::SpellsCastMatchingThisTurn` (Arclight Phoenix).
    let three_cast = read(
        "Name:ThreeSpellWatch\nManaCost:1 U\nTypes:Creature\nPT:1/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ C | SVarCompare$ GE3 | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\n\
         SVar:C:Count$ThisTurnCast_Instant.YouCtrl,Sorcery.YouCtrl",
    );
    assert!(
        three_cast.abilities[0].contains("Amount::SpellsCastMatchingThisTurn"),
        "{}",
        three_cast.abilities[0]
    );

    // Omitted `Defined$` on spell `Origin$ Stack | Destination$ Exile` -> `Effect::ExileSource`.
    let exile_self = read(
        "Name:OneShotDraw\nManaCost:U\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 1 | SubAbility$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Stack | Destination$ Exile",
    );
    assert!(
        exile_self.abilities[0].contains("Effect::ExileSource"),
        "{}",
        exile_self.abilities[0]
    );

    // A joined origin must search both zones; an alternative may skip the library.
    let dual_search = read(
        "Name:DualTutor\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Library,Graveyard | Destination$ Hand | ChangeType$ Land.Basic | ChangeNum$ 1",
    );
    assert!(
        dual_search.abilities[0].contains("Effect::SearchLibraryAndGraveyard")
            && dual_search.abilities[0].contains("find: &Find::HAND"),
        "{}",
        dual_search.abilities[0]
    );

    // Graveyard any-number target (`Count$ValidGraveyard`) -> `up_to(..., 255)`.
    let any_gy = read(
        "Name:MassShuffle\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Library | Shuffle$ True | ValidTgts$ Creature.YouOwn | TargetMin$ 0 | TargetMax$ X\n\
         SVar:X:Count$ValidGraveyard Creature.YouOwn",
    );
    assert!(
        any_gy.abilities[0].contains("TargetReq::up_to(") && any_gy.abilities[0].contains(", 255)"),
        "{}",
        any_gy.abilities[0]
    );

    // Hybrid `Pump` with `NumAtt`/`NumDef` + `HIDDEN` combat modifier.
    let lure_pump = read(
        "Name:DominatePump\nManaCost:3 G G\nTypes:Sorcery\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ +3 | NumDef$ +3 | KW$ HIDDEN All creatures able to block CARDNAME do so.",
    );
    assert!(
        lure_pump.abilities[0].contains("Effect::PumpTarget")
            && lure_pump.abilities[0].contains("Modifier::MustBeBlockedByAllAble"),
        "{}",
        lure_pump.abilities[0]
    );

    // `PutCounter` with `Defined$ Self & Targeted` on the targeting line itself.
    let dual_counter = read(
        "Name:PairGrower\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         A:AB$ PutCounter | Cost$ 2 T | Defined$ Self & Targeted | ValidTgts$ Creature.YouCtrl | TargetMin$ 0 | TargetMax$ 1 | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        dual_counter.abilities[0].contains("Effect::AddCounter {")
            && dual_counter.abilities[0]
                .contains("Effect::AddCounterFilter { filter: &Filter::This"),
        "{}",
        dual_counter.abilities[0]
    );

    // Multi-sacrifice `RememberSacrificed` -> `SacrificeNOrElse` and `PlayerMaySacrificeNOr`.
    let sac_two = read(
        "Name:HungryDemon\nManaCost:3 B\nTypes:Creature\nPT:5/5\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ S\n\
         SVar:S:DB$ Sacrifice | Defined$ You | Amount$ 2 | SacValid$ Creature | RememberSacrificed$ True | SubAbility$ F\n\
         SVar:F:DB$ LoseLife | Defined$ You | LifeAmount$ 4 | ConditionCheckSVar$ X | ConditionSVarCompare$ LT2 | SubAbility$ C\n\
         SVar:C:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Amount",
    );
    assert!(
        sac_two.abilities[0].contains("Effect::SacrificeNOrElse {")
            && sac_two.abilities[0].contains("count: 2"),
        "{}",
        sac_two.abilities[0]
    );

    // `FlipUntilYouLose` with `WinSubAbility$` reading `Wins` -> `after` + `CoinsWonThisResolution`.
    let coin_cat = read(
        "Name:LuckyCat\nManaCost:5 R R\nTypes:Creature\nPT:4/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ F\n\
         SVar:F:DB$ FlipCoin | FlipUntilYouLose$ True | WinSubAbility$ G\n\
         SVar:G:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ Wins",
    );
    assert!(
        coin_cat.abilities[0]
            .contains("Effect::FlipUntilLose { max_flips: None, per_win: &[], after: &[")
            && coin_cat.abilities[0].contains("Amount::CoinsWonThisResolution"),
        "{}",
        coin_cat.abilities[0]
    );

    // Dual-target `TargetOnly -> TargetOnly -> Pump` lowers to `PumpTarget` + `PumpTargetSlot`.
    let two_pump = read(
        "Name:TwinBoost\nManaCost:1 G\nTypes:Instant\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | SubAbility$ T2\n\
         SVar:T2:DB$ TargetOnly | ValidTgts$ Creature.OppCtrl | SubAbility$ P\n\
         SVar:P:DB$ Pump | Defined$ Targeted | NumAtt$ +2 | NumDef$ +2",
    );
    assert!(
        two_pump.abilities[0].contains("Effect::PumpTarget {")
            && two_pump.abilities[0].contains("Effect::PumpTargetSlot { slot: TargetSlot::Second")
            && two_pump.abilities[0].contains("second_targets = Some("),
        "{}",
        two_pump.abilities[0]
    );

    // #436: Parley self-counter must emit `Effect::AddCounterFilter(&Filter::This)`, not nonexistent `AddCounterAmount`.
    let parley_counter = read(
        "Name:EnvoyParley\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Pk\n\
         SVar:Pk:DB$ PeekAndReveal | Defined$ Player | RememberRevealed$ True | SubAbility$ Dr\n\
         SVar:Dr:DB$ Draw | Defined$ Player | SubAbility$ Pc\n\
         SVar:Pc:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X | SubAbility$ Cl\n\
         SVar:Cl:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Valid Card.nonLand",
    );
    assert!(
        parley_counter.abilities[0]
            .contains("Effect::AddCounterFilter { filter: &Filter::This, kind: CounterKind::P1P1")
            && !parley_counter.abilities[0].contains("AddCounterAmount"),
        "{}",
        parley_counter.abilities[0]
    );
}

#[test]
fn wave16c_incubate_exploited_warped_snow_and_supported_apis() {
    for api in ["Incubate", "MultiplyCounter", "Earthbend", "ChangeTargets"] {
        assert!(crate::scriptgen::is_supported_api(api), "{api}");
    }

    // Incubate fixed, repeated, and spell-mana-value driven.
    let inc = read(
        "Name:Hatchery\nManaCost:2 W\nTypes:Sorcery\n\
         A:SP$ Incubate | Amount$ 3 | Times$ 2",
    );
    assert!(
        inc.abilities[0].contains("Effect::incubate(3), Effect::incubate(3)"),
        "{}",
        inc.abilities[0]
    );
    let inc_cast = read(
        "Name:CastHatch\nManaCost:3 U\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card.nonCreature | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ I\n\
         SVar:I:DB$ Incubate | Amount$ TriggeredSpellAbility$CardManaCostLKI",
    );
    assert!(
        inc_cast.abilities[0]
            .contains("Effect::Incubate { who: PlayerRel::You, count: Amount::EventManaValue }"),
        "{}",
        inc_cast.abilities[0]
    );
    let inc_x = read(
        "Name:CountedHatch\nManaCost:X W\nTypes:Sorcery\n\
         A:SP$ Incubate | Amount$ 2 | Times$ X\nSVar:X:Count$xPaid",
    );
    assert!(
        inc_x.abilities[0]
            .contains("Effect::Repeat { times: Amount::X, effects: &[Effect::incubate(2)] }"),
        "{}",
        inc_x.abilities[0]
    );

    // Exploited self trigger + filtered exploiter/exploited + TriggeredExploited$CardPower.
    let exp_self = read(
        "Name:SadistTest\nManaCost:1 B\nTypes:Creature\nPT:1/3\n\
         T:Mode$ Exploited | ValidCard$ Creature | ValidSource$ Card.Self | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        exp_self.abilities[0].contains("Trigger::EXPLOITED_THIS"),
        "{}",
        exp_self.abilities[0]
    );
    let exp_cond = read(
        "Name:PowerExploit\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Exploited | ValidCard$ Creature.!token | ValidSource$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1 | ConditionCheckSVar$ X | ConditionSVarCompare$ GE3\n\
         SVar:X:TriggeredExploited$CardPower",
    );
    assert!(
        exp_cond.abilities[0].contains("Trigger::Exploited {")
            && exp_cond.abilities[0].contains("Amount::EventPower"),
        "{}",
        exp_cond.abilities[0]
    );

    // SpellWarped trigger, WarpCostPaid, SpellWarpedThisTurn, and SnowManaWasSpent.
    let warp_trig = read(
        "Name:WarpWatcher\nManaCost:1 U\nTypes:Creature\nPT:2/1\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidSA$ Spell.Warp | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        warp_trig.abilities[0]
            .contains("Trigger::SpellWarped { who: PlayerRel::You, filter: &Filter::Any }"),
        "{}",
        warp_trig.abilities[0]
    );
    let warp_cond = read(
        "Name:WarpBonus\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 2 | SubAbility$ Extra\n\
         SVar:Extra:DB$ Draw | Defined$ You | NumCards$ 1 | ConditionDefined$ Self | ConditionPresent$ Card.CastSa Spell.Warp | ConditionCompare$ EQ1",
    );
    assert!(
        warp_cond.abilities[0].contains("Condition::WarpCostPaid"),
        "{}",
        warp_cond.abilities[0]
    );
    let warp_turn = read(
        "Name:WarpEnd\nManaCost:1 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ W | SVarCompare$ GE1 | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1\n\
         SVar:W:Count$ThisTurnCast_Card.YouCtrl+CastSa Spell.Warp",
    );
    assert!(
        warp_turn.abilities[0].contains("Condition::SpellWarpedThisTurn(Some(PlayerRel::You))"),
        "{}",
        warp_turn.abilities[0]
    );
    let snow_spent = read(
        "Name:FrostTap\nManaCost:4 U\nTypes:Creature\nPT:4/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1 | ConditionCheckSVar$ S\n\
         SVar:S:Count$CastTotalManaSpent Snow",
    );
    assert!(
        snow_spent.abilities[0].contains("Condition::SnowManaWasSpent"),
        "{}",
        snow_spent.abilities[0]
    );
}

#[test]
fn wave16c_multiply_counter_and_earthbend() {
    // MultiplyCounter: self, targeted, Valid filter, and multi-target; refuses Multiplier$ 3, omitted CounterType$.
    let dbl_valid = read(
        "Name:SpineDoubler\nManaCost:1 G\nTypes:Creature\nPT:2/2\n\
         A:AB$ MultiplyCounter | Cost$ 3 G G | Defined$ Valid Creature.YouCtrl | CounterType$ P1P1",
    );
    assert!(
        dbl_valid.abilities[0].contains(
            "Effect::DoubleCountersFilter { filter: &Filter::YOUR_CREATURE, kind: CounterKind::P1P1 }"
        ),
        "{}",
        dbl_valid.abilities[0]
    );
    let dbl_tgt = read(
        "Name:TargetDoubler\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ MultiplyCounter | ValidTgts$ Creature.YouCtrl | CounterType$ P1P1",
    );
    assert!(
        dbl_tgt.abilities[0].contains(
            "Effect::DoubleCountersFilter { filter: &Filter::Reference, kind: CounterKind::P1P1 }"
        ),
        "{}",
        dbl_tgt.abilities[0]
    );
    let triple = read(
        "Name:TripleGood\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ MultiplyCounter | ValidTgts$ Creature | CounterType$ P1P1 | Multiplier$ 3",
    );
    assert!(
        triple.abilities[0].contains(
            "Effect::MultiplyCounters { subject: CounterSubject::Targets, kind: Some(CounterKind::P1P1), factor: 3 }"
        ),
        "{}",
        triple.abilities[0]
    );
    let all_kinds = read(
        "Name:AllKindsGood\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ MultiplyCounter | ValidTgts$ Creature | Multiplier$ 2",
    );
    assert!(
        all_kinds.abilities[0].contains(
            "Effect::MultiplyCounters { subject: CounterSubject::Targets, kind: None, factor: 2 }"
        ),
        "{}",
        all_kinds.abilities[0]
    );
    assert!(refused(
        "Name:BadMultOne\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ MultiplyCounter | ValidTgts$ Creature | CounterType$ P1P1 | Multiplier$ 1"
    ));
    let dbl_multi = read(
        "Name:MultiTargetDouble\nManaCost:2 G\nTypes:Sorcery\n\
         A:SP$ MultiplyCounter | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 2 | CounterType$ P1P1",
    );
    assert!(
        dbl_multi.abilities[0].contains(
            "Effect::RememberTargetsThen { then: &[Effect::DoubleCountersFilter { filter: &Filter::IsRemembered, kind: CounterKind::P1P1 }] }"
        ) && dbl_multi.abilities[0].contains("TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)"),
        "{}",
        dbl_multi.abilities[0]
    );

    // Earthbend: implicit YOUR_LAND target. A counted number and a second
    // earthbend are in `tests/lane_effects.rs`.
    let eb = read(
        "Name:LandBender\nManaCost:1 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ E\n\
         SVar:E:DB$ Earthbend | Num$ 2",
    );
    assert!(
        eb.abilities[0].contains("Effect::Earthbend(2)")
            && eb.abilities[0].contains("TargetSpec::Object(&Filter::YOUR_LAND)"),
        "{}",
        eb.abilities[0]
    );
}

#[test]
fn wave16c_change_targets_and_sweeps() {
    let deflect = read(
        "Name:DeflectSpell\nManaCost:3 U\nTypes:Instant\n\
         A:SP$ ChangeTargets | TargetType$ Spell.singleTarget | ValidTgts$ Card",
    );
    assert!(
        deflect.abilities[0].contains("Effect::ChangeTarget { to: &Filter::Any }")
            && deflect.abilities[0].contains("TargetSpec::Spell(&Filter::WithSingleTarget)"),
        "{}",
        deflect.abilities[0]
    );
    let magnet = read(
        "Name:MagnetFish\nManaCost:2 U\nTypes:Creature\nPT:1/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | OptionalDecider$ You | Execute$ C\n\
         SVar:C:DB$ ChangeTargets | TargetType$ Instant.singleTarget,Sorcery.singleTarget | ValidTgts$ Card | DefinedMagnet$ Self | ChangeSingleTarget$ True",
    );
    assert!(
        magnet.abilities[0].contains("Effect::ChangeTarget { to: &Filter::This }")
            && magnet.statics.contains("Filter::WithSingleTarget"),
        "{} / {}",
        magnet.abilities[0],
        magnet.statics
    );
    let swat = read(
        "Name:SwatSpell\nManaCost:2 R\nTypes:Instant\n\
         A:SP$ ChangeTargets | TargetType$ Spell,Activated,Triggered | Optional$ True | ValidTgts$ Card,Emblem",
    );
    assert!(
        swat.abilities[0].contains("Effect::ChooseNewTargets")
            && swat.abilities[0].contains("TargetSpec::SpellOrAbility(&Filter::Any)"),
        "{}",
        swat.abilities[0]
    );
    let one_of_many = read(
        "Name:OneOfManyMagnet\nManaCost:2 U\nTypes:Creature\nPT:1/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ C\n\
         SVar:C:DB$ ChangeTargets | TargetType$ Spell,Activated,Triggered | ValidTgts$ Card,Emblem | DefinedMagnet$ Self | ChangeSingleTarget$ True",
    );
    assert!(
        one_of_many.abilities[0].contains("Effect::ChangeOneTarget {"),
        "{}",
        one_of_many.abilities[0]
    );

    // DealDamage sweep: DamageSource$ TriggeredTarget on DamageDoneOnce.
    let reflect_dmg = read(
        "Name:SpiteRaptor\nManaCost:4 R\nTypes:Creature\nPT:5/5\n\
         T:Mode$ DamageDoneOnce | ValidTarget$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ R\n\
         SVar:R:DB$ DealDamage | ValidTgts$ Any | NumDmg$ X | DamageSource$ TriggeredTarget\n\
         SVar:X:TriggerCount$DamageAmount",
    );
    assert!(
        reflect_dmg.abilities[0].contains("Effect::EventObjectDealsDamage {"),
        "{}",
        reflect_dmg.abilities[0]
    );

    // Phase.CheckSVar sweep: YourLifeTotal & ValidHand Card.YouOwn.
    let phase_life = read(
        "Name:LifeCheck\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | CheckSVar$ L | SVarCompare$ GE30 | Execute$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1\n\
         SVar:L:Count$YourLifeTotal",
    );
    assert!(
        phase_life.abilities[0].contains("Amount::LifeTotal(PlayerRel::You)"),
        "{}",
        phase_life.abilities[0]
    );

    // Reanimate with permanent Pump modifier.
    let perm_reanim = read(
        "Name:HasteReanim\nManaCost:4 B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn | RememberChanged$ True | SubAbility$ P\n\
         SVar:P:DB$ Pump | Defined$ Remembered | Duration$ Permanent | KW$ Haste",
    );
    assert!(
        perm_reanim.abilities[0].contains("Effect::GraveyardToBattlefieldModified {")
            && perm_reanim.abilities[0].contains("Modifier::AddKeyword(KeywordSet::HASTE)"),
        "{}",
        perm_reanim.abilities[0]
    );
}

#[test]
fn wave17c_wave8b_scry_monstrosity_and_suspect() {
    for api in [
        "Monstrosity",
        "Suspect",
        "Radiation",
        "ExchangeControl",
        "MoveCounter",
        "LosesGame",
        "SkipPhase",
    ] {
        assert!(crate::scriptgen::is_supported_api(api), "{api}");
    }

    // Mode$ Scry trigger + TriggerCount$Amount -> EventAmount.
    let scry_trig = read(
        "Name:ScrySeer\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Scry | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ P\n\
         SVar:P:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ X\n\
         SVar:X:TriggerCount$Amount",
    );
    assert!(
        scry_trig.abilities[0].contains("Trigger::Scried { who: PlayerRel::You }")
            && scry_trig.abilities[0].contains("Amount::EventAmount"),
        "{}",
        scry_trig.abilities[0]
    );

    // Monstrosity via PutCounter | Monstrosity$ + BecomeMonstrous trigger + IsMonstrous condition.
    let monster = read(
        "Name:GorgonMon\nManaCost:3 B B\nTypes:Creature\nPT:2/5\n\
         A:AB$ PutCounter | Cost$ 5 B B | Monstrosity$ 3\n\
         T:Mode$ BecomeMonstrous | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ D\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | IsPresent$ Card.Self+IsMonstrous | TriggerZones$ Battlefield | Execute$ Dr\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ X\n\
         SVar:X:TriggerCount$Amount\n\
         SVar:Dr:DB$ Draw | Defined$ You | NumCards$ 1",
    );
    assert!(
        monster.abilities[0].contains("Effect::Monstrosity(Amount::Fixed(3))")
            && monster.abilities[1].contains("Trigger::BecomesMonstrous")
            && monster.abilities[1].contains("Amount::EventAmount")
            && monster.abilities[2].contains("condition = Some(Condition::IsMonstrous)"),
        "{:?}",
        monster.abilities
    );

    // Suspect / Unsuspect via AlterAttribute (Self, Targeted, Valid filter, Branch inline Count$Valid).
    let suspect_branch = read(
        "Name:SuspectBranch\nManaCost:1 B\nTypes:Creature\nPT:2/1\n\
         A:AB$ Branch | Cost$ 2 B | BranchConditionSVar$ Count$Valid Card.Self+IsSuspected | TrueSubAbility$ C | FalseSubAbility$ S\n\
         SVar:C:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1\n\
         SVar:S:DB$ AlterAttribute | Attributes$ Suspected",
    );
    assert!(
        suspect_branch.abilities[0].contains("Condition::IsSuspected")
            && suspect_branch.abilities[0]
                .contains("Effect::Suspect { target: TargetSpec::ThisObject }"),
        "{}",
        suspect_branch.abilities[0]
    );
    let unsuspect = read(
        "Name:Absolver\nManaCost:3 W\nTypes:Sorcery\n\
         A:SP$ AlterAttribute | Defined$ Valid Creature.OppCtrl | Attributes$ Suspected | Activate$ False",
    );
    assert!(
        unsuspect.abilities[0].contains(
            "Effect::Unsuspect { target: TargetSpec::Object(&Filter::OPPONENT_CREATURE) }"
        ),
        "{}",
        unsuspect.abilities[0]
    );
}

#[test]
fn wave17c_radiation_exchange_move_lose_skip_and_sweeps() {
    // Radiation -> Effect::Rad.
    let rad = read(
        "Name:RadBlast\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ Radiation | ValidTgts$ Player | Num$ 2",
    );
    assert!(
        rad.abilities[0]
            .contains("Effect::Rad { who: PlayerRel::Chosen, amount: Amount::Fixed(2) }"),
        "{}",
        rad.abilities[0]
    );

    // ExchangeControlOfEventAndTarget and source exchange.
    let exch = read(
        "Name:SwapAura\nManaCost:3 R\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Artifact | TriggerZones$ Battlefield | Execute$ E\n\
         SVar:E:DB$ ExchangeControl | Defined$ TriggeredCard | ValidTgts$ Artifact.OppCtrl",
    );
    assert!(
        exch.abilities[0].contains("Effect::ExchangeControlOfEventAndTarget"),
        "{}",
        exch.abilities[0]
    );
    let source_exchange = read(
        "Name:SourceSwap\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         A:AB$ ExchangeControl | Cost$ 2 U U | Defined$ Self | ValidTgts$ Creature | SpellDescription$ Swap with target creature.",
    );
    assert!(
        source_exchange.abilities[0].contains("Effect::ExchangeControlOfSourceAndTarget")
            && source_exchange.abilities[0]
                .contains("target = Some(TargetSpec::Object(&Filter::CREATURE))"),
        "{}",
        source_exchange.abilities[0]
    );
    // Optional MoveCounterToEvent + LoseGame + SkipNextCombatPhase + dynamic Scry + optional Draw + RemoveAllCountersSelf.
    let opt_move = read(
        "Name:GraftMove\nManaCost:2 G\nTypes:Creature\nPT:0/0\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.Other | TriggerZones$ Battlefield | Execute$ M\n\
         SVar:M:DB$ MoveCounter | Source$ Self | Defined$ TriggeredCardLKICopy | CounterType$ P1P1 | CounterNum$ 1 | Optional$ True",
    );
    assert!(
        opt_move.abilities[0].contains(
            "Effect::MayDo { effects: &[Effect::MoveCounterToEvent { kind: CounterKind::P1P1 }] }"
        ),
        "{}",
        opt_move.abilities[0]
    );
    let lose_skip = read(
        "Name:PactRisk\nManaCost:1 B\nTypes:Instant\n\
         A:SP$ SkipPhase | ValidTgts$ Opponent | Phase$ BeginCombat | IsCurse$ True | SubAbility$ L\n\
         SVar:L:DB$ LosesGame | Defined$ You",
    );
    assert!(
        lose_skip.abilities[0]
            .contains("Effect::SkipNextCombatPhase { player: PlayerRel::Chosen }")
            && lose_skip.abilities[0].contains("Effect::LoseGame"),
        "{}",
        lose_skip.abilities[0]
    );
    let skip_untap = read(
        "Name:SkipUntap\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ SkipPhase | ValidTgts$ Opponent | Step$ Untap",
    );
    assert!(
        skip_untap.abilities[0].contains(
            "Effect::SkipNext { player: PlayerRel::Chosen, part: SkippedPart::UntapStep }"
        ),
        "{skip_untap:?}"
    );
    let dyn_scry = read(
        "Name:SnowScry\nManaCost:3 U U\nTypes:Instant\n\
         A:SP$ Scry | ScryNum$ X | SubAbility$ D\n\
         SVar:D:DB$ Draw | Defined$ You | NumCards$ 1 | Optional$ True\n\
         SVar:X:Count$CastTotalManaSpent Snow",
    );
    assert!(
        dyn_scry.abilities[0].contains("Effect::Scry { amount: Amount::SnowManaSpentToCast }")
            && dyn_scry.abilities[0].contains("Effect::MayDo { effects: &[Effect::draw(1)] }"),
        "{}",
        dyn_scry.abilities[0]
    );
}

#[test]
fn exchange_control_two_distinct_targets() {
    let creature = "Name:Pair Exchange\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ ExchangeControl | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature";
    let result = read(creature);
    let ability = &result.abilities[0];
    assert!(ability.contains("Effect::ExchangeControl"), "{ability}");
    assert!(
        ability.contains("targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))"),
        "{ability}"
    );
    assert!(
        ability.contains("second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)).with_constraint(TargetConstraint::DistinctFromPriorTargetGroups))"),
        "{ability}"
    );

    let land = read(&creature.replace("Creature", "Land"));
    assert!(land.abilities[0].contains("TargetSpec::Object(&Filter::LAND)"));
    assert!(land.abilities[0].contains("TargetConstraint::DistinctFromPriorTargetGroups"));
    let unique = read(&format!("{creature} | TargetUnique$ True"));
    assert!(unique.abilities[0].contains("TargetConstraint::DistinctFromPriorTargetGroups"));
    let controlled = read(&creature.replace("Creature", "Creature.YouCtrl"));
    assert!(controlled.abilities[0].contains("Filter::YOUR_CREATURE"));
    // "You may exchange" is asked as the exchange resolves.
    let optional = read(&format!("{creature} | Optional$ True"));
    assert!(
        optional.abilities[0].contains("Effect::MayDo { effects: &[Effect::ExchangeControl] }"),
        "{}",
        optional.abilities[0]
    );

    for modifier in [
        " | Defined$ Self",
        " | TargetUnique$ False",
        " | TargetsWithSameCardType$ True",
        " | TargetsWithDifferentControllers$ True",
        " | TargetingPlayer$ Opponent",
        " | TargetsWithDefinedController$ Opponent",
        " | TargetsWithoutSameCreatureType$ True",
        " | SubAbility$ Follow",
        " | RememberExchanged$ True",
    ] {
        assert!(refused(&format!("{creature}{modifier}")), "{modifier}");
    }
    assert!(refused(&creature.replace("TargetMin$ 2", "TargetMin$ 1")));
    assert!(refused(&creature.replace("TargetMax$ 2", "TargetMax$ 3")));
    assert!(refused(
        &creature.replace("ValidTgts$ Creature", "ValidTgts$ Player")
    ));
    assert!(refused(&creature.replace(
        "Types:Sorcery",
        "Types:Instant Arcane\nK:Splice:Arcane:3 U"
    )));
}

#[test]
fn exchange_control_modal_target_groups_stay_scoped_to_one_mode() {
    let pairs = "Name:Modal Pair Exchange\nManaCost:3 U\nTypes:Sorcery\n\
         A:SP$ Charm | CharmNum$ 2 | Choices$ M1,M2\n\
         SVar:M1:DB$ ExchangeControl | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature\n\
         SVar:M2:DB$ ExchangeControl | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Artifact";
    assert!(refused(pairs));

    let single = read(&pairs.replace("CharmNum$ 2", "CharmNum$ 1"));
    assert_eq!(
        single.abilities[0]
            .matches("Effect::ExchangeControl")
            .count(),
        2
    );
    assert!(single.abilities[0].contains("ModeCount::ONE"));

    let prior_creature = pairs.replace(
        "DB$ ExchangeControl | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature",
        "DB$ Destroy | ValidTgts$ Creature",
    );
    assert!(refused(&prior_creature));

    let prior_player = pairs.replace(
        "DB$ ExchangeControl | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature",
        "DB$ DealDamage | ValidTgts$ Player | NumDmg$ 1",
    );
    assert!(read(&prior_player).abilities[0].contains("Effect::ExchangeControl"));

    let later_creature = pairs.replace(
        "DB$ ExchangeControl | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Artifact",
        "DB$ Destroy | ValidTgts$ Creature",
    );
    assert!(read(&later_creature).abilities[0].contains("Effect::ExchangeControl"));

    let repeat = later_creature.replace("CharmNum$ 2", "CharmNum$ 2 | CanRepeatModes$ True");
    assert!(refused(&repeat));

    let conditional = pairs.replace(
        "ValidTgts$ Artifact",
        "ValidTgts$ Artifact | Condition$ Metalcraft",
    );
    assert!(refused(&conditional));
    assert!(
        read(&conditional.replace("CharmNum$ 2", "CharmNum$ 1")).abilities[0]
            .contains("Effect::IfCondition")
    );

    let later_distinct = "Name:Modal Exchange and Bounce\nManaCost:4 U\nTypes:Sorcery\n\
         A:SP$ Charm | CharmNum$ 2 | Choices$ Swap,Bounce\n\
         SVar:Swap:DB$ ExchangeControl | TargetMin$ 2 | TargetMax$ 2 | ValidTgts$ Creature\n\
         SVar:Bounce:DB$ ChangeZone | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Hand | SubAbility$ BounceOther\n\
         SVar:BounceOther:DB$ ChangeZone | ValidTgts$ Creature | TargetUnique$ True | Origin$ Battlefield | Destination$ Hand";
    assert!(refused(later_distinct));
    assert!(
        read(&later_distinct.replace("CharmNum$ 2", "CharmNum$ 1")).abilities[0]
            .contains("Effect::ExchangeControl")
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave18c_cost_and_spell_keywords() {
    // Strive: per-extra-target mana cost on spells only.
    let strive = read(
        "Name:MultiBolt\nManaCost:R\nTypes:Instant\n\
         K:Strive:2 R\n\
         A:SP$ DealDamage | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ MaxTgts | NumDmg$ 2\n\
         SVar:MaxTgts:Count$Valid Creature",
    );
    assert!(
        strive
            .abilities
            .iter()
            .any(|a| a == "AbilityDef::strive(mana!(\"{2}{R}\"))"),
        "{:?}",
        strive.abilities
    );
    for bad in [
        "Name:BadStriveCreature\nManaCost:1 R\nTypes:Creature\nPT:2/2\nK:Strive:1 R",
        "Name:BadStriveDup\nManaCost:R\nTypes:Instant\nK:Strive:1 R\nK:Strive:2 R\n\
         A:SP$ Draw | NumCards$ 1",
        "Name:BadStriveNonMana\nManaCost:R\nTypes:Instant\nK:Strive:Sac<1/Creature>\n\
         A:SP$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // AlternateAdditionalCost -> CostPart::Either(&cost_a, &cost_b).
    let sac_or_mana = read(
        "Name:GrimTribute\nManaCost:B\nTypes:Sorcery\n\
         K:AlternateAdditionalCost:Sac<1/Creature>:3 B\n\
         A:SP$ Draw | NumCards$ 2",
    );
    assert_eq!(
        sac_or_mana.mandatory_additional_costs,
        vec!["CostPart::Either(&cost!(Sacrifice(&Filter::YOUR_CREATURE)), &cost!(\"{3}{B}\"))"]
    );
    let multi_type_sac = read(
        "Name:ScrapTribute\nManaCost:1 B\nTypes:Instant\n\
         K:AlternateAdditionalCost:Sac<1/Creature;Artifact/artifact or creature>:4\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert!(
        multi_type_sac.mandatory_additional_costs[0]
            .starts_with("CostPart::Either(&cost!(Sacrifice(")
            && multi_type_sac.mandatory_additional_costs[0].ends_with(", &cost!(\"{4}\"))"),
        "{:?}",
        multi_type_sac.mandatory_additional_costs
    );
    let forage_or_mana = read(
        "Name:ForestTithe\nManaCost:1 B\nTypes:Instant\n\
         K:AlternateAdditionalCost:Forage:B\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert_eq!(
        forage_or_mana.mandatory_additional_costs,
        vec!["CostPart::Either(&cost!(Forage), &cost!(\"{B}\"))"]
    );
    let discard_or_mana = read(
        "Name:ThoughtTithe\nManaCost:U\nTypes:Sorcery\n\
         K:AlternateAdditionalCost:Discard<1/Card>:2\n\
         A:SP$ Draw | NumCards$ 2",
    );
    assert_eq!(
        discard_or_mana.mandatory_additional_costs,
        vec!["CostPart::Either(&cost!(Discard(&Filter::Any)), &cost!(\"{2}\"))"]
    );
    let life_or_mana = read(
        "Name:BloodTithe\nManaCost:B\nTypes:Sorcery\n\
         K:AlternateAdditionalCost:PayLife<5>:2\n\
         A:SP$ Draw | NumCards$ 2",
    );
    assert_eq!(
        life_or_mana.mandatory_additional_costs,
        vec!["CostPart::Either(&cost!(PayLife(5)), &cost!(\"{2}\"))"]
    );
    // When Forge's `AlternateAdditionalCost` lists branches opposite to Oracle
    // (Bitter Triumph, Annihilating Glare, Deadly Precision), `CostPart::Either`
    // follows printed Oracle order while preserving already-aligned scripts
    // like Redirect Lightning.
    let bitter = read(
        "Name:Bitter Triumph\nManaCost:1 B\nTypes:Instant\n\
         K:AlternateAdditionalCost:PayLife<3>:Discard<1/Card>\n\
         A:SP$ Destroy | ValidTgts$ Creature,Planeswalker\n\
         Oracle:As an additional cost to cast this spell, discard a card or pay 3 life.\\nDestroy target creature or planeswalker.",
    );
    assert_eq!(
        bitter.mandatory_additional_costs,
        vec!["CostPart::Either(&cost!(Discard(&Filter::Any)), &cost!(PayLife(3)))"]
    );
    let deadly = read(
        "Name:Deadly Precision\nManaCost:B\nTypes:Sorcery\n\
         K:AlternateAdditionalCost:Sac<1/Creature;Artifact/artifact or creature>:4\n\
         A:SP$ Destroy | ValidTgts$ Creature\n\
         Oracle:As an additional cost to cast this spell, pay {4} or sacrifice an artifact or creature.\\nDestroy target creature.",
    );
    assert!(
        deadly.mandatory_additional_costs[0]
            .starts_with("CostPart::Either(&cost!(\"{4}\"), &cost!(Sacrifice("),
        "{:?}",
        deadly.mandatory_additional_costs
    );
    let redirect = read(
        "Name:Redirect Lightning\nManaCost:R\nTypes:Instant Lesson\n\
         K:AlternateAdditionalCost:PayLife<5>:2\n\
         A:SP$ ChangeTargets | TargetType$ SpellAbility.singleTarget | ValidTgts$ Card,Emblem\n\
         Oracle:As an additional cost to cast this spell, pay 5 life or pay {2}.\\nChange the target of target spell or ability with a single target.",
    );
    assert_eq!(
        redirect.mandatory_additional_costs,
        vec!["CostPart::Either(&cost!(PayLife(5)), &cost!(\"{2}\"))"]
    );
    let grave_or_mana = read(
        "Name:CryptTithe\nManaCost:W\nTypes:Instant\n\
         K:AlternateAdditionalCost:ExileFromGrave<2/Card>:1 W\n\
         A:SP$ GainLife | LifeAmount$ 3",
    );
    assert_eq!(
        grave_or_mana.mandatory_additional_costs,
        vec![
            "CostPart::Either(&cost!(ExileFromGraveyard(&Filter::Any), ExileFromGraveyard(&Filter::Any)), &cost!(\"{1}{W}\"))"
        ]
    );
    let tap_or_mana = read(
        "Name:GearTithe\nManaCost:1 U\nTypes:Instant\n\
         K:AlternateAdditionalCost:tapXType<1/Artifact>:1\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert!(
        tap_or_mana.mandatory_additional_costs[0]
            .contains("TapN { filter: &Filter::YOUR_ARTIFACT, count: 1 }")
            && tap_or_mana.mandatory_additional_costs[0].ends_with(", &cost!(\"{1}\"))"),
        "{:?}",
        tap_or_mana.mandatory_additional_costs
    );
    for bad in [
        "Name:BadThreeWay\nManaCost:B\nTypes:Sorcery\nK:AlternateAdditionalCost:Sac<1/Creature>:Discard<1/Card>:PayLife<4>\nA:SP$ Draw | NumCards$ 1",
        "Name:BadOneWay\nManaCost:B\nTypes:Sorcery\nK:AlternateAdditionalCost:Sac<1/Creature>\nA:SP$ Draw | NumCards$ 1",
        "Name:BadRevealEither\nManaCost:1 B\nTypes:Creature\nPT:2/2\nK:AlternateAdditionalCost:Reveal<2/SameColor>:1",
        "Name:BadDupEither\nManaCost:B\nTypes:Sorcery\nK:AlternateAdditionalCost:PayLife<2>:1\nK:AlternateAdditionalCost:Discard<1/Card>:2\nA:SP$ Draw | NumCards$ 1",
        "Name:BadLandEither\nTypes:Land\nK:AlternateAdditionalCost:PayLife<2>:1",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // Transmute.
    let transmute = read(
        "Name:MindTutor\nManaCost:1 U U\nTypes:Sorcery\n\
         K:Transmute:1 U U\n\
         A:SP$ Draw | NumCards$ 1",
    );
    assert!(
        transmute
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::TRANSMUTE")
    );
    assert!(
        transmute
            .abilities
            .iter()
            .any(|a| a == "AbilityDef::transmute(mana!(\"{1}{U}{U}\"))"),
        "{:?}",
        transmute.abilities
    );
    assert!(refused(
        "Name:BadTransmuteLand\nTypes:Land\nK:Transmute:1 U U"
    ));
    assert!(refused(
        "Name:BadTransmuteDup\nManaCost:2 U\nTypes:Sorcery\nK:Transmute:1 U U\nK:Transmute:1 B B\nA:SP$ Draw | NumCards$ 1"
    ));

    // Scavenge (including {0}).
    let scavenge =
        read("Name:MossRotter\nManaCost:1 G\nTypes:Creature Zombie\nPT:2/1\nK:Scavenge:2 G");
    assert!(
        scavenge
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::SCAVENGE")
    );
    assert_eq!(
        scavenge.abilities,
        vec!["AbilityDef::scavenge(mana!(\"{2}{G}\"))"]
    );
    let scavenge_zero =
        read("Name:FreeRotter\nManaCost:BG\nTypes:Creature Plant Zombie\nPT:1/1\nK:Scavenge:0");
    assert_eq!(
        scavenge_zero.abilities,
        vec!["AbilityDef::scavenge(mana!(\"{0}\"))"]
    );
    assert!(refused(
        "Name:BadScavengeSpell\nManaCost:1 G\nTypes:Sorcery\nK:Scavenge:2 G\nA:SP$ Draw | NumCards$ 1"
    ));

    // Outlast (including hybrid mana).
    let outlast =
        read("Name:DuneGuard\nManaCost:1 W\nTypes:Creature Human Soldier\nPT:2/1\nK:Outlast:GW");
    assert!(outlast.keywords.iter().any(|k| k == "KeywordSet::OUTLAST"));
    assert_eq!(
        outlast.abilities,
        vec![
            "activated!(cost!(\"{G/W}\", TapSelf), &[Effect::AddCounterSource { kind: CounterKind::P1P1, amount: Amount::Fixed(1) }], timing = ActivationTiming::SorcerySpeed)"
        ]
    );
    assert!(refused(
        "Name:BadOutlastSpell\nManaCost:W\nTypes:Instant\nK:Outlast:W\nA:SP$ GainLife | LifeAmount$ 1"
    ));

    // Reinforce (fixed N and variable X without card-level SVar:X).
    let reinforce_n =
        read("Name:ScoutAide\nManaCost:2 G\nTypes:Creature Elf\nPT:2/2\nK:Reinforce:2:1 G");
    assert!(
        reinforce_n
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::REINFORCE")
    );
    assert_eq!(
        reinforce_n.abilities,
        vec![
            "activated!(cost!(\"{1}{G}\", DiscardSelf), &[Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::Fixed(2) }], target = Some(TargetSpec::Object(&Filter::CREATURE)), zone = ActivationZone::Hand)"
        ]
    );
    let reinforce_x = read(
        "Name:BannerSwell\nManaCost:3 W W\nTypes:Instant\nK:Reinforce:X:X W W\nA:SP$ GainLife | LifeAmount$ 2",
    );
    assert!(
        reinforce_x
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::REINFORCE")
    );
    assert!(
        reinforce_x.abilities.iter().any(|a| {
            a == "activated!(cost!(\"{X}{W}{W}\", DiscardSelf), &[Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::X }], target = Some(TargetSpec::Object(&Filter::CREATURE)), zone = ActivationZone::Hand)"
        }),
        "{:?}",
        reinforce_x.abilities
    );
    for bad in [
        "Name:BadReinforceZero\nManaCost:1 W\nTypes:Creature\nPT:1/1\nK:Reinforce:0:1 W",
        "Name:BadReinforceNoX\nManaCost:1 W\nTypes:Creature\nPT:1/1\nK:Reinforce:X:2 W",
        "Name:BadReinforceLand\nTypes:Land\nK:Reinforce:1:W",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // Freerunning (mana, X mana, and Return cost part).
    let fr_mana =
        read("Name:RoofBlade\nManaCost:3 B\nTypes:Creature Assassin\nPT:3/2\nK:Freerunning:1 B");
    assert_eq!(
        fr_mana.alternative_costs,
        vec!["AlternativeCost::freerunning(cost!(\"{1}{B}\"))"]
    );
    let fr_bounce = read(
        "Name:MistStep\nManaCost:2 U\nTypes:Instant\nK:Freerunning:Return<1/Creature.Blue/blue creature>\nA:SP$ Draw | NumCards$ 1",
    );
    assert!(
        fr_bounce.alternative_costs[0]
            .starts_with("AlternativeCost::freerunning(cost!(ReturnToHand("),
        "{:?}",
        fr_bounce.alternative_costs
    );
    let fr_x = read(
        "Name:RoofRaid\nManaCost:2 R\nTypes:Sorcery\nK:Freerunning:X R\nA:SP$ Draw | NumCards$ X\nSVar:X:Count$xPaid",
    );
    assert_eq!(
        fr_x.alternative_costs,
        vec!["AlternativeCost::freerunning(cost!(\"{X}{R}\"))"]
    );
    assert!(refused(
        "Name:BadFreerunningLand\nTypes:Land\nK:Freerunning:1 B"
    ));

    // Sneak.
    let sneak = read("Name:ShadowStalker\nManaCost:2 U\nTypes:Creature Ninja\nPT:2/2\nK:Sneak:1 U");
    assert_eq!(
        sneak.abilities,
        vec!["AbilityDef::sneak(cost!(\"{1}{U}\"))"]
    );
    assert!(refused(
        "Name:BadSneakDup\nManaCost:2 U\nTypes:Creature\nPT:2/2\nK:Sneak:1 U\nK:Sneak:U"
    ));
    assert!(refused("Name:BadSneakLand\nTypes:Land\nK:Sneak:1 U"));

    // Splice (Arcane mana, Instant/Sorcery mana, and non-mana Sacrifice cost).
    let splice_arcane = read(
        "Name:SpiritSpark\nManaCost:1 R\nTypes:Instant Arcane\nK:Splice:Arcane:1 R\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 2",
    );
    assert!(
        splice_arcane
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::SPLICE")
    );
    assert!(
        splice_arcane
            .statics
            .contains("Filter::HasSubtype(subtypes::spell::ARCANE)")
            && splice_arcane
                .abilities
                .iter()
                .any(|a| a.starts_with("AbilityDef::splice_mana(&SPLICE")
                    && a.ends_with("mana!(\"{1}{R}\"))")),
        "{} / {:?}",
        splice_arcane.statics,
        splice_arcane.abilities
    );
    let splice_inst_sorc = read(
        "Name:WeaveBolt\nManaCost:1 U\nTypes:Instant\nK:Splice:Instant,Sorcery:2 U R\nA:SP$ Draw | NumCards$ 1",
    );
    assert!(
        splice_inst_sorc
            .abilities
            .iter()
            .any(|a| a
                == "AbilityDef::splice_mana(&Filter::INSTANT_OR_SORCERY, mana!(\"{2}{U}{R}\"))"),
        "{:?}",
        splice_inst_sorc.abilities
    );
    let splice_sac = read(
        "Name:PeakRitual\nManaCost:1 R\nTypes:Instant Arcane\nK:Splice:Arcane:Sac<2/Mountain>\nA:SP$ GainLife | LifeAmount$ 2",
    );
    assert!(
        splice_sac
            .abilities
            .iter()
            .any(|a| a.starts_with("AbilityDef::splice(&SPLICE") && a.contains("Sacrifice(")),
        "{:?}",
        splice_sac.abilities
    );
    for bad in [
        "Name:BadSpliceCreature\nManaCost:1 R\nTypes:Creature\nPT:2/2\nK:Splice:Arcane:1 R",
        "Name:BadSpliceGainLife\nManaCost:1 B\nTypes:Instant Arcane\nK:Splice:Arcane:GainLife<5/Player.Opponent>\nA:SP$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // Awaken.
    let awaken = read(
        "Name:TideSurge\nManaCost:2 U\nTypes:Sorcery\nK:Awaken:3:4 U\nA:SP$ Draw | NumCards$ 1",
    );
    assert!(awaken.keywords.iter().any(|k| k == "KeywordSet::AWAKEN"));
    assert!(
        awaken
            .abilities
            .iter()
            .any(|a| a == "AbilityDef::awaken(3, mana!(\"{4}{U}\"))"),
        "{:?}",
        awaken.abilities
    );
    for bad in [
        "Name:BadAwakenCreature\nManaCost:2 U\nTypes:Creature\nPT:2/2\nK:Awaken:3:4 U",
        "Name:BadAwakenZero\nManaCost:2 U\nTypes:Sorcery\nK:Awaken:0:4 U\nA:SP$ Draw | NumCards$ 1",
        "Name:BadAwakenDup\nManaCost:2 U\nTypes:Sorcery\nK:Awaken:3:4 U\nK:Awaken:4:5 U\nA:SP$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // Conspire (single and duplicate stack instances).
    let conspire =
        read("Name:TwinFlare\nManaCost:1 R\nTypes:Instant\nK:Conspire\nA:SP$ Draw | NumCards$ 1");
    assert_eq!(conspire.keywords, vec!["KeywordSet::CONSPIRE"]);
    let dup_conspire = read(
        "Name:DoubleFlare\nManaCost:2 R\nTypes:Instant\nK:Conspire\nK:Conspire\nA:SP$ Draw | NumCards$ 1",
    );
    assert_eq!(dup_conspire.keywords, vec!["KeywordSet::CONSPIRE"]);
    assert!(
        dup_conspire.abilities.iter().any(|a| {
            a == "static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::CONSPIRE), zone = ZoneRef::Stack)"
        }),
        "{:?}",
        dup_conspire.abilities
    );
    assert!(refused(
        "Name:BadConspireCreature\nManaCost:2 R\nTypes:Creature\nPT:2/2\nK:Conspire"
    ));
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave18c_permanent_keywords_cipher_and_opening_hand() {
    // Umbra armor on Aura only.
    let umbra = read(
        "Name:BearCoat\nManaCost:1 G\nTypes:Enchantment Aura\nK:Enchant:Creature\nK:Umbra armor",
    );
    assert!(
        umbra
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::UMBRA_ARMOR")
    );
    assert!(refused(
        "Name:BadUmbraCreature\nManaCost:1 G\nTypes:Creature\nPT:2/2\nK:Umbra armor"
    ));

    // Mobilize (fixed N and SVar X).
    let mob_n =
        read("Name:CampCaptain\nManaCost:2 R\nTypes:Creature Warrior\nPT:2/2\nK:Mobilize:2");
    assert!(mob_n.keywords.iter().any(|k| k == "KeywordSet::MOBILIZE"));
    assert_eq!(
        mob_n.abilities,
        vec!["triggered!(Trigger::Attacks(&Filter::This), &[Effect::mobilize(2)])"]
    );
    let mob_x = read(
        "Name:GraveMarshal\nManaCost:2 B\nTypes:Creature Warrior\nPT:2/2\nK:Mobilize:X\n\
         SVar:X:Count$ValidGraveyard Creature.YouOwn",
    );
    assert!(mob_x.keywords.iter().any(|k| k == "KeywordSet::MOBILIZE"));
    assert!(
        mob_x.abilities[0].contains("Effect::Mobilize(Amount::CountOf {"),
        "{}",
        mob_x.abilities[0]
    );
    for bad in [
        "Name:BadMobSpell\nManaCost:2 R\nTypes:Sorcery\nK:Mobilize:1\nA:SP$ Draw | NumCards$ 1",
        "Name:BadMobZero\nManaCost:2 R\nTypes:Creature\nPT:2/2\nK:Mobilize:0",
        "Name:BadMobNoSvar\nManaCost:2 R\nTypes:Creature\nPT:2/2\nK:Mobilize:X",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // Afterlife & Afflict.
    let afterlife =
        read("Name:ChoirShade\nManaCost:1 W B\nTypes:Creature Spirit\nPT:2/2\nK:Afterlife:2");
    assert!(
        afterlife
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::AFTERLIFE")
    );
    assert_eq!(
        afterlife.abilities,
        vec![
            "triggered!(Trigger::Dies(&Filter::This), &[Effect::CreateTokenN { token: &generated_tokens::SPIRIT_1_1_WHITE_BLACK_FLYING, amount: Amount::Fixed(2) }])"
        ]
    );
    let afflict =
        read("Name:DuneBrawler\nManaCost:2 R\nTypes:Creature Minotaur\nPT:3/2\nK:Afflict:3");
    assert!(afflict.keywords.iter().any(|k| k == "KeywordSet::AFFLICT"));
    assert_eq!(
        afflict.abilities,
        vec![
            "triggered!(Trigger::BecomesBlocked, &[Effect::LoseLife { amount: Amount::Fixed(3), target: PlayerRel::DefendingPlayer }])"
        ]
    );
    assert!(refused(
        "Name:BadAfterlifeSpell\nManaCost:1 B\nTypes:Sorcery\nK:Afterlife:1\nA:SP$ Draw | NumCards$ 1"
    ));
    assert!(refused(
        "Name:BadAfflictArtifact\nManaCost:2\nTypes:Artifact\nK:Afflict:2"
    ));

    // Sunburst, Ravenous, Graft.
    let sunburst = read("Name:PrismGolem\nManaCost:4\nTypes:Artifact Creature\nPT:0/0\nK:Sunburst");
    assert_eq!(sunburst.enter_modifiers, vec!["EnterModifier::Sunburst"]);
    assert!(refused(
        "Name:BadSunburstInstant\nManaCost:2\nTypes:Instant\nK:Sunburst\nA:SP$ Draw | NumCards$ 1"
    ));

    let ravenous = read("Name:StarHydra\nManaCost:X G\nTypes:Creature Hydra\nPT:0/0\nK:Ravenous");
    assert!(
        ravenous
            .keywords
            .iter()
            .any(|k| k == "KeywordSet::RAVENOUS")
    );
    assert_eq!(ravenous.enter_modifiers, vec!["EnterModifier::ravenous()"]);
    assert_eq!(ravenous.abilities, vec!["AbilityDef::ravenous_draw()"]);
    assert!(refused(
        "Name:BadRavenousNoX\nManaCost:2 G\nTypes:Creature\nPT:2/2\nK:Ravenous"
    ));

    let graft = read("Name:OozeGraft\nManaCost:3 G\nTypes:Creature Ooze\nPT:0/0\nK:Graft:3");
    assert!(graft.keywords.iter().any(|k| k == "KeywordSet::GRAFT"));
    assert_eq!(graft.enter_modifiers, vec!["EnterModifier::graft(3)"]);
    assert_eq!(graft.abilities, vec!["AbilityDef::graft_trigger()"]);
    assert!(refused(
        "Name:BadGraftZero\nManaCost:2 G\nTypes:Creature\nPT:0/0\nK:Graft:0"
    ));

    // Tribute + linked TrigNotTribute ETB trigger.
    let tribute = read(
        "Name:OmenHydra\nManaCost:3 G\nTypes:Creature Hydra\nPT:3/3\nK:Tribute:2\n\
         SVar:TrigNotTribute:DB$ Destroy | ValidTgts$ Artifact",
    );
    assert!(tribute.keywords.iter().any(|k| k == "KeywordSet::TRIBUTE"));
    assert_eq!(tribute.enter_modifiers, vec!["EnterModifier::tribute(2)"]);
    assert!(
        tribute.abilities[0].contains("Trigger::ETB")
            && tribute.abilities[0]
                .contains("Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT))")
            && tribute.abilities[0].contains("condition = Some(Condition::TributeWasNotPaid)"),
        "{}",
        tribute.abilities[0]
    );
    assert!(refused(
        "Name:BadTributeMissingTrig\nManaCost:3 G\nTypes:Creature\nPT:3/3\nK:Tribute:2\n\
         Oracle:Tribute 2\\nWhen this creature enters, if tribute wasn't paid, draw a card."
    ));

    // Champion.
    let champ =
        read("Name:BogHero\nManaCost:3 G\nTypes:Creature Goblin\nPT:4/4\nK:Champion:Creature");
    assert!(champ.keywords.iter().any(|k| k == "KeywordSet::CHAMPION"));
    assert_eq!(
        champ.abilities,
        vec!["AbilityDef::champion(&Filter::CREATURE)"]
    );
    let champ_or = read(
        "Name:ClanHero\nManaCost:3 R\nTypes:Creature Goblin\nPT:4/4\nK:Champion:Goblin,Wizard",
    );
    assert!(
        champ_or.statics.contains("GOBLIN")
            && champ_or.statics.contains("WIZARD")
            && champ_or.abilities[0].starts_with("AbilityDef::champion(&CHAMPION"),
        "{} / {:?}",
        champ_or.statics,
        champ_or.abilities
    );
    assert!(refused(
        "Name:BadChampSpell\nManaCost:2 R\nTypes:Sorcery\nK:Champion:Goblin\nA:SP$ Draw | NumCards$ 1"
    ));

    // Cipher post-pass appends Effect::Cipher into spell!(&[...]).
    let cipher = read(
        "Name:HiddenPing\nManaCost:1 U B\nTypes:Sorcery\nK:Cipher\n\
         A:SP$ LoseLife | ValidTgts$ Player | LifeAmount$ 2",
    );
    assert!(cipher.keywords.iter().any(|k| k == "KeywordSet::CIPHER"));
    assert!(
        cipher.abilities.len() == 1
            && cipher.abilities[0].contains(", Effect::Cipher], targets = Some("),
        "{:?}",
        cipher.abilities
    );
    assert!(refused(
        "Name:BadCipherCreature\nManaCost:2 U\nTypes:Creature\nPT:2/2\nK:Cipher"
    ));
    assert!(refused(
        "Name:BadCipherOverload\nManaCost:1 U\nTypes:Sorcery\nK:Cipher\nK:Overload:4 U\n\
         A:SP$ Tap | ValidTgts$ Creature"
    ));

    // Firebending (fixed, power, creature count; refuses Experience).
    let fb_n =
        read("Name:FlameDisciple\nManaCost:1 R\nTypes:Creature Monk\nPT:2/1\nK:Firebending:2");
    assert!(fb_n.keywords.iter().any(|k| k == "KeywordSet::FIREBENDING"));
    assert_eq!(
        fb_n.abilities,
        vec!["triggered!(Trigger::Attacks(&Filter::This), &[Effect::Firebend(Amount::Fixed(2))])"]
    );
    let fb_pow = read(
        "Name:FlameMaster\nManaCost:2 R\nTypes:Creature Monk\nPT:3/2\n\
         K:Firebending:X:, where X is this creature's power.\nSVar:X:Count$CardPower",
    );
    assert_eq!(
        fb_pow.abilities,
        vec![
            "triggered!(Trigger::Attacks(&Filter::This), &[Effect::Firebend(Amount::SourcePower)])"
        ]
    );
    assert!(refused(
        "Name:BadFirebendExp\nManaCost:2 R\nTypes:Creature\nPT:2/2\nK:Firebending:X:prose\n\
         SVar:X:Count$YourCountersTICKET"
    ));

    // MayEffectFromOpeningHand: Leyline, Gemstone Caverns, Reveal at first upkeep + honest refusals.
    let leyline = read(
        "Name:LeylineSample\nManaCost:2 W W\nTypes:Enchantment\n\
         K:MayEffectFromOpeningHand:FromHand\n\
         SVar:FromHand:DB$ ChangeZone | Defined$ Self | Origin$ Hand | Destination$ Battlefield",
    );
    assert_eq!(
        leyline.abilities,
        vec!["AbilityDef::OPENING_HAND_ON_BATTLEFIELD"]
    );
    let caverns = read(
        "Name:GemSample\nTypes:Legendary Land\n\
         K:MayEffectFromOpeningHand:FromOpeningHand:!PlayFirst\n\
         SVar:FromOpeningHand:DB$ ChangeZone | Defined$ Self | Origin$ Hand | Destination$ Battlefield | SubAbility$ Luck\n\
         SVar:Luck:DB$ PutCounter | CounterType$ LUCK | CounterNum$ 1 | Defined$ Self | SubAbility$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Origin$ Hand | Destination$ Exile | ChangeType$ Card | ChangeNum$ 1 | Mandatory$ True",
    );
    assert_eq!(
        caverns.abilities,
        vec![
            "AbilityDef::Replacement(ReplacementRule::OpeningHandBattlefieldWithLuckCounterExilingHandCard)"
        ]
    );
    let reveal_upkeep = read(
        "Name:UpkeepHerald\nManaCost:4 U U\nTypes:Creature Sphinx\nPT:5/5\n\
         K:MayEffectFromOpeningHand:RevealCard\n\
         SVar:RevealCard:DB$ Reveal | RevealDefined$ Self | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | Triggers$ Trig\n\
         SVar:Trig:Mode$ Phase | Phase$ Upkeep | OneOff$ True | Execute$ M\n\
         SVar:M:DB$ Mill | NumCards$ 7 | Defined$ Player.Opponent",
    );
    assert_eq!(
        reveal_upkeep.abilities,
        vec![
            "AbilityDef::opening_hand_reveal_at_first_upkeep(&[Effect::Mill { amount: Amount::Fixed(7), target: PlayerRel::Opponent }])"
        ]
    );
    for bad in [
        // "your first upkeep" (`ValidPlayer$ You`) != "the first upkeep" (`NextUpkeepOfAnyone`).
        "Name:BadYourUpkeep\nManaCost:3 U\nTypes:Creature\nPT:4/4\n\
         K:MayEffectFromOpeningHand:RevealCard\n\
         SVar:RevealCard:DB$ Reveal | RevealDefined$ Self | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | Triggers$ Trig | Duration$ Permanent\n\
         SVar:Trig:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | OneOff$ True | Execute$ S\n\
         SVar:S:DB$ Scry | ScryNum$ 3",
        // First main phase is not first upkeep.
        "Name:BadFirstMain\nManaCost:4 G G\nTypes:Creature\nPT:6/7\n\
         K:MayEffectFromOpeningHand:RevealCard\n\
         SVar:RevealCard:DB$ Reveal | RevealDefined$ Self | SubAbility$ Eff\n\
         SVar:Eff:DB$ Effect | Triggers$ Trig | Duration$ Permanent\n\
         SVar:Trig:Mode$ Phase | Phase$ Main1 | ValidPlayer$ You | OneOff$ True | Execute$ M\n\
         SVar:M:DB$ Mana | Produced$ G",
        // BecomeStartingPlayer stays refused.
        "Name:BadStarter\nManaCost:2 R\nTypes:Creature\nPT:2/2\n\
         K:MayEffectFromOpeningHand:RevealCard:!PlayFirst\n\
         SVar:RevealCard:DB$ Reveal | RevealDefined$ Self | BecomeStartingPlayer$ True",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // etbCounter Morbid condition and CreaturesDiedThisTurn count.
    let etb_morbid = read(
        "Name:GraveSlime\nManaCost:2 B\nTypes:Creature Ooze\nPT:1/1\n\
         K:etbCounter:P1P1:2:CheckSVar$ M:enters with two counters if a creature died\n\
         SVar:M:Count$Morbid.1.0",
    );
    assert_eq!(
        etb_morbid.enter_modifiers,
        vec![
            "EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: Amount::Fixed(2), condition: Condition::CreaturesDiedThisTurnAtLeast(1) }"
        ]
    );
    let etb_died = read(
        "Name:DeathSlime\nManaCost:3 B\nTypes:Creature Ooze\nPT:0/0\n\
         K:etbCounter:P1P1:X:no condition\n\
         SVar:X:Count$ThisTurnEntered_Graveyard_from_Battlefield_Creature",
    );
    assert_eq!(
        etb_died.enter_modifiers,
        vec![
            "EnterModifier::WithCounters { kind: CounterKind::P1P1, amount: Amount::CreaturesDiedThisTurn }"
        ]
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn wave18c_triggers_and_conditions() {
    // Mode$ Mutates (self only, with or without TriggerZones$ Battlefield).
    let mutates_bare = read(
        "Name:MutantBeast\nManaCost:2 G\nTypes:Creature Beast\nPT:3/3\n\
         T:Mode$ Mutates | ValidCard$ Card.Self | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(
        mutates_bare.abilities,
        vec!["triggered!(Trigger::Mutates, &[Effect::draw(1)])"]
    );
    assert!(refused(
        "Name:BadOtherMutates\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Mutates | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1"
    ));

    // Mode$ AbilityCast -> Trigger::AbilityActivated.
    let ab_cast = read(
        "Name:PulseWatcher\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ AbilityCast | ValidActivatingPlayer$ You | ValidSA$ SpellAbility.!ManaAbility | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(
        ab_cast.abilities,
        vec![
            "triggered!(Trigger::AbilityActivated { filter: &Filter::Any, who: PlayerRel::You, tap_cost: None, mana_ability: Some(false) }, &[Effect::draw(1)])"
        ]
    );
    let ab_cast_zone = read(
        "Name:HarshWatcher\nManaCost:1 R\nTypes:Enchantment\n\
         T:Mode$ AbilityCast | ValidActivatingPlayer$ Opponent | ValidCard$ Creature.inZoneBattlefield,Land.inZoneBattlefield | ValidSA$ Activated.!hasTapCost | TriggerZones$ Battlefield | Execute$ L\n\
         SVar:L:DB$ LoseLife | Defined$ Opponent | LifeAmount$ 2",
    );
    assert!(
        ab_cast_zone
            .statics
            .contains("Filter::InZone(ZoneRef::Battlefield)")
            && ab_cast_zone.abilities[0].contains(
                "who: PlayerRel::EachOpponent, tap_cost: Some(false), mana_ability: None"
            ),
        "{} / {}",
        ab_cast_zone.statics,
        ab_cast_zone.abilities[0]
    );
    for bad in [
        "Name:BadKeywordAb\nManaCost:2 R\nTypes:Enchantment\n\
         T:Mode$ AbilityCast | ValidActivatingPlayer$ You | ValidSA$ Activated.Backup | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadZonelessAb\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ AbilityCast | ValidCard$ Card.Self | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "{bad}");
    }

    // Mode$ CommitCrime (battlefield once-per-turn, graveyard zone, opponent).
    let crime_once = read(
        "Name:OutlawSpy\nManaCost:1 B\nTypes:Creature Rogue\nPT:2/1\n\
         T:Mode$ CommitCrime | ValidPlayer$ You | ActivationLimit$ 1 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(
        crime_once.abilities,
        vec!["triggered!(Trigger::COMMITTED_CRIME_ONCE_PER_TURN, &[Effect::draw(1)])"]
    );
    let crime_gy = read(
        "Name:GraveOutlaw\nManaCost:1 B\nTypes:Creature Skeleton\nPT:2/1\n\
         T:Mode$ CommitCrime | ValidPlayer$ You | TriggerZones$ Graveyard | Execute$ G\n\
         SVar:G:DB$ GainLife | LifeAmount$ 1",
    );
    assert_eq!(
        crime_gy.abilities,
        vec![
            "triggered!(Trigger::COMMITTED_CRIME, &[Effect::gain_life(1)], zone = TriggerZone::Graveyard)"
        ]
    );
    let crime_opp = read(
        "Name:LawWatcher\nManaCost:2 W\nTypes:Creature Advisor\nPT:2/2\n\
         T:Mode$ CommitCrime | ValidPlayer$ Opponent | TriggerZones$ Battlefield | Execute$ G\n\
         SVar:G:DB$ GainLife | LifeAmount$ 2",
    );
    assert_eq!(
        crime_opp.abilities,
        vec![
            "triggered!(Trigger::CommittedCrime { who: PlayerRel::EachOpponent, once_per_turn: false }, &[Effect::gain_life(2)])"
        ]
    );

    // Mode$ ManaExpend.
    let expend = read(
        "Name:RaccoonScout\nManaCost:2 G\nTypes:Creature Raccoon\nPT:3/3\n\
         T:Mode$ ManaExpend | Amount$ 4 | Player$ You | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(
        expend.abilities,
        vec![
            "triggered!(Trigger::Expended { who: PlayerRel::You, threshold: 4 }, &[Effect::draw(1)])"
        ]
    );
    assert!(refused(
        "Name:BadExpendZero\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ManaExpend | Amount$ 0 | Player$ You | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1"
    ));

    // Mode$ RingTemptsYou (with and without Graveyard zone; ValidCard$ is the
    // creature chosen).
    let ring = read(
        "Name:RingScholar\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n\
         T:Mode$ RingTemptsYou | ValidPlayer$ You | TriggerZones$ Graveyard | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(
        ring.abilities,
        vec![
            "triggered!(Trigger::RingTemptsYou { who: PlayerRel::You }, &[Effect::draw(1)], zone = TriggerZone::Graveyard)"
        ]
    );
    assert!(refused(
        "Name:BadRingCard\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ RingTemptsYou | ValidPlayer$ You | ValidCard$ Creature.YouCtrl+Other | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1"
    ));

    // Mode$ Clashed (won_only true/false; refuses Won$ False).
    let clash_won = read(
        "Name:ClashSage\nManaCost:2 U\nTypes:Creature Wizard\nPT:2/2\n\
         T:Mode$ Clashed | ValidPlayer$ You | Won$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(
        clash_won.abilities,
        vec![
            "triggered!(Trigger::Clashed { who: PlayerRel::You, won_only: true }, &[Effect::draw(1)])"
        ]
    );
    assert!(refused(
        "Name:BadClashLost\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Clashed | ValidPlayer$ You | Won$ False | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1"
    ));

    // Mode$ Firebend.
    let fb_trig = read(
        "Name:EmberTutor\nManaCost:2 R\nTypes:Creature Monk\nPT:2/2\n\
         T:Mode$ Firebend | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(
        fb_trig.abilities,
        vec!["triggered!(Trigger::Firebends(PlayerRel::You), &[Effect::draw(1)])"]
    );

    // WerewolfTransformCondition & WerewolfUntransformCondition.
    let wolf_front = read(
        "Name:WolfFront\nManaCost:1 G\nTypes:Creature Human Werewolf\nPT:2/2\n\
         T:Mode$ Phase | Phase$ Upkeep | WerewolfTransformCondition$ True | TriggerZones$ Battlefield | Execute$ Tr\n\
         SVar:Tr:DB$ SetState | Defined$ Self | Mode$ Transform",
    );
    assert!(
        wolf_front.abilities[0].contains("StepKind::Upkeep, whose: PlayerRel::EachPlayer")
            && wolf_front.abilities[0]
                .contains("condition = Some(Condition::NoSpellsCastLastTurn)"),
        "{}",
        wolf_front.abilities[0]
    );
    let wolf_back = read(
        "Name:WolfBack\nTypes:Creature Werewolf\nPT:3/3\n\
         T:Mode$ Phase | Phase$ Upkeep | WerewolfUntransformCondition$ True | TriggerZones$ Battlefield | Execute$ Tr\n\
         SVar:Tr:DB$ SetState | Defined$ Self | Mode$ Transform",
    );
    assert!(
        wolf_back.abilities[0]
            .contains("condition = Some(Condition::APlayerCastLastTurnAtLeast(2))"),
        "{}",
        wolf_back.abilities[0]
    );

    // Wave 9-10b conditions: CommittedCrimeThisTurn, Morbid, YouCastNoSpellThisTurn, ExpendedThisTurn, HasRingBearer, Number$ SVarCompare.
    let crime_cond = read(
        "Name:CrimeCheck\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ C | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:C:Count$CommittedCrimeThisTurn.1.0\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        crime_cond.abilities[0]
            .contains("condition = Some(Condition::CommittedCrimeThisTurn(PlayerRel::You))"),
        "{}",
        crime_cond.abilities[0]
    );
    let morbid_cond = read(
        "Name:MorbidWatch\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ M | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:M:Count$Morbid.1.0\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        morbid_cond.abilities[0]
            .contains("condition = Some(Condition::CreaturesDiedThisTurnAtLeast(1))"),
        "{}",
        morbid_cond.abilities[0]
    );
    let no_spell_cond = read(
        "Name:QuietWatch\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ S | SVarCompare$ EQ0 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:S:Count$ThisTurnCast_Card.YouCtrl\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        no_spell_cond.abilities[0].contains("condition = Some(Condition::YouCastNoSpellThisTurn)"),
        "{}",
        no_spell_cond.abilities[0]
    );
    let ring_cond = read(
        "Name:RingWatch\nManaCost:1 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | IsPresent$ Creature.YouCtrl+IsRingbearer | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        ring_cond.abilities[0].contains("condition = Some(Condition::HasRingBearer)"),
        "{}",
        ring_cond.abilities[0]
    );
    let expend_cond = read(
        "Name:ExpendWatch\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ E | SVarCompare$ GE4 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:E:Count$ManaExpendedThisTurn\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        expend_cond.abilities[0].contains("condition = Some(Condition::ExpendedThisTurn(4))"),
        "{}",
        expend_cond.abilities[0]
    );
    let num_svar_cmp = read(
        "Name:ExpendGoal\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ E | SVarCompare$ GEY | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:E:Count$ManaExpendedThisTurn\n\
         SVar:Y:Number$6\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        num_svar_cmp.abilities[0].contains("condition = Some(Condition::ExpendedThisTurn(6))"),
        "{}",
        num_svar_cmp.abilities[0]
    );
}

#[test]
fn wave19c_phase_check_svar_rules_and_refusals() {
    // 1. `TriggeredPlayer$` hand/life/library/graveyard/life-gained on `Mode$ Phase`.
    let active_hand = read(
        "Name:HandRack\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Opponent | CheckSVar$ H | SVarCompare$ LE2 | TriggerZones$ Battlefield | Execute$ Ping\n\
         SVar:H:TriggeredPlayer$CardsInHand\n\
         SVar:Ping:DB$ LoseLife | Defined$ TriggeredPlayer | LifeAmount$ 2",
    );
    assert!(
        active_hand
            .statics
            .contains("Condition::AmountAtLeast(Amount::HandSize(PlayerRel::ActivePlayer), 3)")
            && active_hand.abilities[0].contains("condition = Some(Condition::Not(&CHECK1))"),
        "{} | {}",
        active_hand.statics,
        active_hand.abilities[0]
    );

    let active_life_half = read(
        "Name:HalfLifeCheck\nManaCost:3 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ Opponent | CheckSVar$ L | SVarCompare$ LTY | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:L:TriggeredPlayer$LifeTotal\n\
         SVar:Y:TriggeredPlayer$StartingLife/HalfDown\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        active_life_half.abilities[0].contains(
            "Condition::AmountCompare { left: &Amount::LifeTotal(PlayerRel::ActivePlayer), \
             op: AmountCmp::LessThan, right: &Amount::Half { base: &Amount::StartingLifeTotal(PlayerRel::ActivePlayer), round_up: false } }"
        ),
        "{}",
        active_life_half.abilities[0]
    );

    let active_gy = read(
        "Name:ActiveYardWatch\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | CheckSVar$ G | SVarCompare$ GE5 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:G:TriggeredPlayer$CardsInGraveyard\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        active_gy.abilities[0].contains(
            "Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::GraveyardOf(PlayerRel::ActivePlayer) }"
        ),
        "{}",
        active_gy.abilities[0]
    );

    let active_vs_you = read(
        "Name:LandRivalry\nManaCost:2 R\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ Player | CheckSVar$ A | SVarCompare$ GTY | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:A:Count$Valid Land.ControlledBy TriggeredPlayer\n\
         SVar:Y:Count$Valid Land.YouCtrl\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        active_vs_you
            .statics
            .contains("Filter::ControlledByActivePlayer")
            && active_vs_you.abilities[0].contains("Filter::YOUR_LAND"),
        "{} | {}",
        active_vs_you.statics,
        active_vs_you.abilities[0]
    );

    // 2. `PlayerCountPropertyYou$SacrificedThisTurn <Subtype>` (positive & negated).
    let clue_sac = read(
        "Name:ClueWatcher\nManaCost:3 G\nTypes:Creature\nPT:3/3\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ C | SVarCompare$ GE3 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:C:PlayerCountPropertyYou$SacrificedThisTurn Clue\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        clue_sac.abilities[0].contains(
            "Condition::SacrificedSubtypeThisTurn { subtype: subtypes::artifact::CLUE, count: 3 }"
        ),
        "{}",
        clue_sac.abilities[0]
    );

    let no_clue_sac = read(
        "Name:QuietClueWatcher\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ C | SVarCompare$ EQ0 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:C:PlayerCountPropertyYou$SacrificedThisTurn Clue\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        no_clue_sac.abilities[0].contains(
            "Condition::Not(&Condition::SacrificedSubtypeThisTurn { subtype: subtypes::artifact::CLUE, count: 1 })"
        ),
        "{}",
        no_clue_sac.abilities[0]
    );
}

#[test]
fn wave19c_phase_check_svar_opp_exile_and_refusals() {
    // `PlayerCountOpponents$HighestValid`: opponent-more, numeric count.
    let opp_more_lands = read(
        "Name:TaxBench\nManaCost:W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckSVar$ Opp | SVarCompare$ GTMine | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:Mine:Count$Valid Land.YouCtrl\n\
         SVar:Opp:PlayerCountOpponents$HighestValid Land.YouCtrl\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        opp_more_lands.abilities[0].contains("Condition::OpponentControlsMore(&Filter::LAND)"),
        "{}",
        opp_more_lands.abilities[0]
    );

    let opp_three_creatures = read(
        "Name:HeartGuard\nManaCost:3 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckSVar$ C | SVarCompare$ GE3 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:C:PlayerCountOpponents$HighestValid Creature.YouCtrl\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        opp_three_creatures.abilities[0].contains("Condition::OpponentControlCount(&")
            && opp_three_creatures.abilities[0].contains(", 3)"),
        "{} | {}",
        opp_three_creatures.statics,
        opp_three_creatures.abilities[0]
    );

    // 4. `ExiledWith$Amount`, `PlayerCountPropertyYou$DamageThisTurn`, `Count$ThisTurnLandPlayed`,
    //    and negated `DifferentCardNames` / `CardTypes` / `HighestCounters.Poison`.
    let exiled_urn = read(
        "Name:VaultUrn\nManaCost:3\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ Player | CheckSVar$ E | SVarCompare$ GE3 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:E:ExiledWith$Amount\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        exiled_urn.abilities[0]
            .contains("Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::LinkedExile }"),
        "{}",
        exiled_urn.abilities[0]
    );

    let dmg_you = read(
        "Name:PainWatch\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ X | SVarCompare$ GE4 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:X:PlayerCountPropertyYou$DamageThisTurn\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        dmg_you.abilities[0].contains("Amount::DamageDealtToYouThisTurn"),
        "{}",
        dmg_you.abilities[0]
    );

    let no_land_played = read(
        "Name:DryTurn\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ L | SVarCompare$ EQ0 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:L:Count$ThisTurnLandPlayed\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        no_land_played.abilities[0]
            .contains("Condition::Not(&Condition::LandsPlayedThisTurnAtLeast(1))"),
        "{}",
        no_land_played.abilities[0]
    );
}

#[test]
fn wave19c_phase_check_svar_negated_and_refusals() {
    let distinct_neg = read(
        "Name:FewDistinctLands\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ N | SVarCompare$ LE3 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:N:Count$Valid Land.YouCtrl$DifferentCardNames\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        distinct_neg.abilities[0].contains("Condition::Not(&Condition::ControlDistinctNames(&")
            && distinct_neg.abilities[0].contains(", 4))"),
        "{}",
        distinct_neg.abilities[0]
    );

    let yard_types_neg = read(
        "Name:ShallowDelirium\nManaCost:1 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ T | SVarCompare$ LT4 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:T:Count$ValidGraveyard Card.YouOwn$CardTypes\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        yard_types_neg.abilities[0]
            .contains("Condition::Not(&Condition::GraveyardTypesAtLeast(4))"),
        "{}",
        yard_types_neg.abilities[0]
    );

    // Wave 16a: `SacrificedThisTurn Permanent` now lowers via `Amount::PermanentsSacrificedThisTurn`.
    let sac_perm = read(
        "Name:SacPerm\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ X | SVarCompare$ GE1 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:X:PlayerCountPropertyYou$SacrificedThisTurn Permanent\nSVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        sac_perm.abilities[0].contains("Amount::PermanentsSacrificedThisTurn"),
        "{}",
        sac_perm.abilities[0]
    );

    // 5. Explicit refusal boundaries: unmodelled `Permanent.Self` on `SacrificedThisTurn`,
    //    `TriggeredPlayer$` outside `Phase`, `LowestCardsInHand` on opponents, and mismatched `HighestValid` RHS.
    for bad in [
        "Name:SacPermSelf\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ X | SVarCompare$ GE1 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:X:PlayerCountPropertyYou$SacrificedThisTurn Permanent.Self\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:NonPhaseActive\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Opponent | CheckSVar$ H | SVarCompare$ LE2 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:H:TriggeredPlayer$CardsInHand\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:OppLowestHand\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckSVar$ H | SVarCompare$ LE1 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:H:PlayerCountOpponents$LowestCardsInHand\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:MismatchOppValid\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckSVar$ Opp | SVarCompare$ GTMine | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:Mine:Count$Valid Creature.YouCtrl\n\
         SVar:Opp:PlayerCountOpponents$HighestValid Land.YouCtrl\nSVar:D:DB$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }
}

#[test]
fn wave19c_command_emblem_effect_phase_and_etb_counter_rules() {
    // 1. Command-zone `Card.Self` self-presence (`Condition::SourceInZone(ZoneRef::Command)`).
    let cmd_self = read(
        "Name:ThroneSage\nManaCost:3 W U B\nTypes:Legendary Creature\nPT:4/5\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Command | IsPresent$ Card.Self | PresentZone$ Command | Execute$ Gain\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ 2",
    );
    assert!(
        cmd_self.abilities[0].contains("zone = TriggerZone::Command")
            && cmd_self.abilities[0].contains("Condition::SourceInZone(ZoneRef::Command)"),
        "{}",
        cmd_self.abilities[0]
    );

    // 2. Emblem trigger omitting `TriggerZones$` defaults to Command zone.
    let emblem_no_zone = read(
        "Name:TelepathEmblem\nManaCost:3 U\nTypes:Legendary Planeswalker\nLoyalty:5\n\
         A:AB$ Effect | Cost$ SubCounter<9/LOYALTY> | Planeswalker$ True | Ultimate$ True | Name$ Emblem — Telepath | Triggers$ MillCast | Duration$ Permanent\n\
         SVar:MillCast:Mode$ SpellCast | ValidActivatingPlayer$ You | Execute$ MillOpp\n\
         SVar:MillOpp:DB$ Mill | ValidTgts$ Opponent | NumCards$ 5",
    );
    assert!(
        emblem_no_zone.abilities[0].contains("Effect::CreateEmblem { abilities: &[")
            && emblem_no_zone.abilities[0].contains("Trigger::SpellCast(&Filter::ControlledByYou)")
            && emblem_no_zone.abilities[0].contains("zone = TriggerZone::Command"),
        "{}",
        emblem_no_zone.abilities[0]
    );

    // 3. `DB$/AB$ Effect` with `Mode$ Phase` delayed triggers (one-off, combat-end remembered, recurring BeginCombat).
    let one_off_upkeep = read(
        "Name:NextUpkeepDraw\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ Effect | Duration$ Permanent | Triggers$ UpkeepDraw\n\
         SVar:UpkeepDraw:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | OneOff$ True | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 2",
    );
    assert!(
        one_off_upkeep.abilities[0].contains(
            "DelayedTriggerWhen::AtStep { step: DelayedStep::Upkeep, whose: Some(PlayerRel::You), \
             this_turn_only: false, recurring: false }"
        ),
        "{}",
        one_off_upkeep.abilities[0]
    );

    let end_step_destroy = read(
        "Name:QuietBlade\nManaCost:B B\nTypes:Creature\nPT:2/1\n\
         A:AB$ Effect | Cost$ 2 B | ValidTgts$ Creature | RememberObjects$ Targeted | Triggers$ KillEnd\n\
         SVar:KillEnd:Mode$ Phase | Phase$ End of Turn | OneOff$ True | Execute$ DoKill\n\
         SVar:DoKill:DB$ Destroy | Defined$ Remembered",
    );
    assert!(
        end_step_destroy.abilities[0].contains(
            "DelayedTriggerWhen::AtStep { step: DelayedStep::EndStep, whose: None, \
             this_turn_only: true, recurring: false }"
        ) && end_step_destroy.abilities[0].contains("remember: TriggerRemember::FirstTarget"),
        "{}",
        end_step_destroy.abilities[0]
    );

    let recurring_combat = read(
        "Name:WarCry\nManaCost:3 R\nTypes:Sorcery\n\
         A:SP$ Effect | Triggers$ EachCombat\n\
         SVar:EachCombat:Mode$ Phase | Phase$ BeginCombat | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        recurring_combat.abilities[0].contains(
            "DelayedTriggerWhen::AtStep { step: DelayedStep::CombatBegin, whose: None, \
             this_turn_only: true, recurring: true }"
        ),
        "{}",
        recurring_combat.abilities[0]
    );

    // Expanded event-trigger modes on `SP$ Effect | Triggers$`.
    let crime_effect = read(
        "Name:CrimeWatchSpell\nManaCost:1 B\nTypes:Instant\n\
         A:SP$ Effect | Triggers$ CrimeTrig\n\
         SVar:CrimeTrig:Mode$ CommitCrime | ValidPlayer$ You | TriggerZones$ Command | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        crime_effect.abilities[0].contains("Trigger::COMMITTED_CRIME"),
        "{}",
        crime_effect.abilities[0]
    );
}

#[test]
fn wave19c_etb_counter_card_name_and_refusals() {
    // `K:etbCounter:` with `Plus.<SVar>` / `Minus.<SVar>` and `Other` stripping on ETB count.
    let etb_sum_other = read(
        "Name:HordeKin\nManaCost:3 R\nTypes:Creature Goblin\nPT:0/0\n\
         K:etbCounter:P1P1:X:no Condition\n\
         SVar:X:Count$Valid Creature.YouCtrl+Red+Other/Plus.B\n\
         SVar:B:Count$Valid Creature.YouCtrl+Black+Other",
    );
    assert!(
        etb_sum_other.enter_modifiers[0].contains("Amount::Sum { left: &Amount::CountOf")
            && !etb_sum_other.statics.contains("Filter::Another"),
        "{} | {:?}",
        etb_sum_other.statics,
        etb_sum_other.enter_modifiers
    );

    let etb_gy_ctrl = read(
        "Name:CryptKin\nManaCost:3 B\nTypes:Creature\nPT:0/0\n\
         K:etbCounter:P1P1:X:no Condition\n\
         SVar:X:Count$LastStateGraveyard Creature.YouCtrl",
    );
    assert!(
        etb_gy_ctrl.enter_modifiers[0].contains("ZoneSel::GraveyardOf(PlayerRel::You)"),
        "{:?}",
        etb_gy_ctrl.enter_modifiers
    );

    // 5. `K:CARDNAME can't attack.` and `K:CARDNAME can't block.`.
    let cant_attack =
        read("Name:FrozenSentry\nManaCost:1 U\nTypes:Creature\nPT:0/4\nK:CARDNAME can't attack.");
    assert_eq!(cant_attack.keywords, ["KeywordSet::CANT_ATTACK"]);
    let cant_block =
        read("Name:RecklessRaider\nManaCost:1 R\nTypes:Creature\nPT:2/1\nK:CARDNAME can't block.");
    assert_eq!(cant_block.keywords, ["KeywordSet::CANT_BLOCK"]);

    // 6. Refusal boundaries: permanent non-OneOff phase effect, Static cleanup phase effect,
    //    bare Main1 phase effect, and `CARDNAME must be blocked if able.` stay refused.
    for bad in [
        "Name:PermLoop\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ Effect | Duration$ Permanent | Triggers$ T\n\
         SVar:T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:StaticPhase\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ Effect | Duration$ Permanent | Triggers$ T\n\
         SVar:T:Mode$ Phase | Phase$ Untap | ValidPlayer$ You | Static$ True | OneOff$ True | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BareMain1\nManaCost:1 G\nTypes:Sorcery\n\
         A:SP$ Effect | Duration$ Permanent | Triggers$ T\n\
         SVar:T:Mode$ Phase | Phase$ Main1 | ValidPlayer$ You | OneOff$ True | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }
}

#[test]
fn wave20c_narrowed_alt_and_reduced_equip() {
    // Subtype-only narrowed Equip prepends `Filter::CREATURE` alongside `ControlledByYou` (CR 702.6a).
    let sub_equip = read(
        "Name:GoblinBlade\nManaCost:1\nTypes:Artifact Equipment\n\
         K:Equip:1:Goblin.YouCtrl:Goblin",
    );
    assert!(
        sub_equip.statics.contains("Filter::CREATURE")
            && sub_equip.statics.contains("subtypes::creature::GOBLIN")
            && sub_equip.statics.contains("Filter::ControlledByYou")
            && sub_equip.abilities[0].contains("ActivationTiming::SorcerySpeed")
            && sub_equip.abilities[0].contains("Effect::AttachSelf"),
        "{} | {:?}",
        sub_equip.statics,
        sub_equip.abilities
    );

    // Multi-subtype narrowed Equip.
    let multi_sub = read(
        "Name:MageStaff\nManaCost:2\nTypes:Artifact Equipment\n\
         K:Equip:1:Creature.YouCtrl+Goblin,Creature.YouCtrl+Wizard:Goblin or Wizard",
    );
    assert!(
        multi_sub.statics.contains("Filter::Or(&[")
            && multi_sub.statics.contains("subtypes::creature::GOBLIN")
            && multi_sub.statics.contains("subtypes::creature::WIZARD"),
        "{}",
        multi_sub.statics
    );

    // Two-colon `ActivationLimit$`.
    let two_colon = read(
        "Name:SacArmor\nManaCost:2\nTypes:Artifact Equipment\n\
         K:Equip:Sac<1/Creature>::ActivationLimit$ 1:Activate only once each turn",
    );
    assert!(
        two_colon.abilities[0].contains("limit = ActivationLimit::PerTurn(1)"),
        "{:?}",
        two_colon.abilities
    );
}

#[test]
fn wave20c_alt_and_reduced_equip() {
    let alt_equip = read(
        "Name:DualCrown\nManaCost:2\nTypes:Artifact Equipment\n\
         K:Equip:2:::AlternateCost$ B",
    );
    assert_eq!(
        alt_equip.abilities,
        ["equip!(cost!(\"{2}\"))", "equip!(cost!(\"{B}\"))"]
    );

    let alt_discard = read(
        "Name:FlailGear\nManaCost:1\nTypes:Artifact Equipment\n\
         K:Equip:3:::AlternateCost$ Discard<1/Card>",
    );
    assert_eq!(
        alt_discard.abilities,
        [
            "equip!(cost!(\"{3}\"))",
            "equip!(cost!(Discard(&Filter::Any)))"
        ]
    );

    let per_count_red = read(
        "Name:PlateMail\nManaCost:3\nTypes:Artifact Equipment\n\
         K:Equip:3:::ReduceCost$ Y:This ability costs {1} less to activate for each other artifact you control\n\
         SVar:Y:Count$Valid Artifact.YouCtrl+Other",
    );
    assert!(
        per_count_red.abilities[0].contains("cost_reduction = Some(CostReduction::PerCount"),
        "{:?}",
        per_count_red.abilities
    );

    let cond_red = read(
        "Name:AnchorGear\nManaCost:2\nTypes:Artifact Equipment\n\
         K:Equip:2:::ReduceCost$ Y:This ability costs {2} less to activate if you have one or fewer cards in hand\n\
         SVar:X:Count$ValidHand Card.YouOwn\n\
         SVar:Y:Count$Compare X LE1.2.0",
    );
    assert!(
        cond_red.abilities[0].contains(
            "cost_reduction = Some(CostReduction::If { condition: Condition::HandSizeAtMost(1), amount: 2 })"
        ),
        "{:?}",
        cond_red.abilities
    );

    for bad in [
        "Name:BadTapEquip\nTypes:Artifact Equipment\nK:Equip:T",
        "Name:BadAltTap\nTypes:Artifact Equipment\nK:Equip:2:::AlternateCost$ T",
        "Name:BadPwEquip\nTypes:Artifact Equipment\nK:Equip:1:Planeswalker.YouCtrl:planeswalker",
        "Name:BadTgtRed\nTypes:Artifact Equipment\nK:Equip:4:::ReduceCost$ X:This ability costs {X} less\nSVar:X:Targeted$CardManaCost",
        "Name:BadUnknownProse\nTypes:Artifact Equipment\nK:Equip:2:::Only while tapped",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }
}

#[test]
fn wave20c_trigger_bool_conditions_and_named_svars() {
    let revolt_phase = read(
        "Name:RevoltWatch\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | Revolt$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        revolt_phase.abilities[0].contains("condition = Some(Condition::Revolt)"),
        "{}",
        revolt_phase.abilities[0]
    );

    let opp_turn_cast = read(
        "Name:NightScout\nManaCost:1 U\nTypes:Creature\nPT:1/2\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You | OpponentTurn$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        opp_turn_cast.abilities[0].contains("condition = Some(Condition::OpponentsTurn)"),
        "{}",
        opp_turn_cast.abilities[0]
    );

    let delirium_atk = read(
        "Name:GraveCharger\nManaCost:2 R\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Delirium$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        delirium_atk.abilities[0].contains("condition = Some(Condition::GraveyardTypesAtLeast(4))"),
        "{}",
        delirium_atk.abilities[0]
    );

    let most_life = read(
        "Name:LifeOgre\nManaCost:G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | APlayerHasMoreLifeThanEachOther$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        most_life.abilities[0].contains("condition = Some(Condition::APlayerHasMostLife)"),
        "{}",
        most_life.abilities[0]
    );

    let revolt_etb = read(
        "Name:RevoltRider\nManaCost:4 G\nTypes:Creature\nPT:4/4\n\
         K:etbCounter:P1P1:2:CheckSVar$ R:Revolt desc\n\
         SVar:R:Count$Revolt.1.0",
    );
    assert_eq!(
        revolt_etb.enter_modifiers,
        [
            "EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: Amount::Fixed(2), condition: Condition::Revolt }"
        ]
    );

    let delirium_etb = read(
        "Name:DeliriumOoze\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         K:etbCounter:P1P1:2:Delirium$ True:Delirium desc",
    );
    assert_eq!(
        delirium_etb.enter_modifiers,
        [
            "EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: Amount::Fixed(2), condition: Condition::GraveyardTypesAtLeast(4) }"
        ]
    );

    for bad in [
        "Name:BadRevoltNone\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ Player | Revolt$ None | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadBothTurnsTrig\nManaCost:1 U\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You | PlayerTurn$ True | OpponentTurn$ True | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }
}

#[test]
fn wave20c_tamiyo_and_lose_control_effect_triggers() {
    let tamiyo_ward = read(
        "Name:StoryCircle\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ Effect | Triggers$ TrigAttack | Duration$ UntilYourNextTurn\n\
         SVar:TrigAttack:Mode$ Attacks | ValidCard$ Creature.OppCtrl | Attacked$ You,Planeswalker.YouCtrl | TriggerZones$ Command | Execute$ Shrink\n\
         SVar:Shrink:DB$ Pump | Defined$ TriggeredAttackerLKICopy | NumAtt$ -2",
    );
    assert!(
        tamiyo_ward.abilities[0].contains(
            "Effect::WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn { effects: &[Effect::PumpFilter { filter: &Filter::Reference"
        ),
        "{}",
        tamiyo_ward.abilities[0]
    );

    let lose_ctrl = read(
        "Name:ControlLeash\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | Triggers$ LostIt | Duration$ Permanent\n\
         SVar:LostIt:Mode$ ChangesController | ValidCard$ Card.IsRemembered | ValidOriginalController$ You | TriggerZones$ Command | Execute$ DropIt\n\
         SVar:DropIt:DB$ Destroy | Defined$ Remembered | SubAbility$ Clean\n\
         SVar:Clean:DB$ ChangeZone | Origin$ Command | Destination$ Exile",
    );
    assert!(
        lose_ctrl.abilities[0].contains(
            "DelayedTriggerWhen::OnObservation { watch: TriggerRemember::FirstTarget, \
             observation: DelayedObservation::YouLoseControl, this_turn_only: false }"
        ) && lose_ctrl.abilities[0].contains("Effect::destroy(TargetSpec::EventObject)"),
        "{}",
        lose_ctrl.abilities[0]
    );

    // Wrong duration on Tamiyo trigger stays refused.
    assert!(refused(
        "Name:BadTamiyoDur\nManaCost:1 U\nTypes:Sorcery\n\
         A:SP$ Effect | Triggers$ TrigAttack | Duration$ Permanent\n\
         SVar:TrigAttack:Mode$ Attacks | ValidCard$ Creature | Attacked$ You,Planeswalker.YouCtrl | TriggerZones$ Command | Execute$ Shrink\n\
         SVar:Shrink:DB$ Pump | Defined$ TriggeredAttackerLKICopy | NumAtt$ -2"
    ));
}

#[test]
fn wave21c_monarch_initiative_dungeon_triggers_and_equip() {
    for (script, expected) in [
        (
            "Name:CrownScout\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckDefinedPlayer$ You.isMonarch | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
            "condition = Some(Condition::IsMonarch(PlayerRel::You))",
        ),
        (
            "Name:UsurperSpy\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckDefinedPlayer$ Opponent.isMonarch | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
            "condition = Some(Condition::IsMonarch(PlayerRel::EachOpponent))",
        ),
        (
            "Name:TorchKeeper\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckDefinedPlayer$ You.hasInitiative | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
            "condition = Some(Condition::HasInitiative(PlayerRel::You))",
        ),
        (
            "Name:DelverSage\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckDefinedPlayer$ You.completedDungeon | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
            "condition = Some(Condition::CompletedADungeon(PlayerRel::You))",
        ),
        (
            "Name:CrimeWatcher\nManaCost:1 B\nTypes:Creature\nPT:1/2\n\
             T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | CheckDefinedPlayer$ You.committedCrimeThisTurn | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
            "condition = Some(Condition::CommittedCrimeThisTurn(PlayerRel::You))",
        ),
        (
            "Name:RoyalHall\nManaCost:3 W\nTypes:Enchantment\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ Player.isMonarch | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
            "StepBegin { step: StepKind::End, whose: PlayerRel::EachPlayer }, &[Effect::draw(1)], condition = Some(Condition::IsMonarch(PlayerRel::ActivePlayer))",
        ),
        (
            "Name:ActiveDrainWatch\nManaCost:2 B\nTypes:Enchantment\n\
             T:Mode$ LifeLost | ValidPlayer$ Opponent.Active | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
            "Trigger::LosesLife(PlayerRel::ActivePlayer), &[Effect::draw(1)], condition = Some(Condition::OpponentsTurn)",
        ),
        (
            "Name:DungeonDoneTrig\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
             T:Mode$ Attacks | ValidCard$ Card.Self | CheckSVar$ X | SVarCompare$ GE1 | TriggerZones$ Battlefield | Execute$ D\n\
             SVar:D:DB$ Draw | NumCards$ 1\nSVar:X:DungeonsCompleted$Amount",
            "condition = Some(Condition::CompletedADungeon(PlayerRel::You))",
        ),
        (
            "Name:NoMonarchTrig\nManaCost:2 W\nTypes:Enchantment\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckSVar$ NM | SVarCompare$ EQ0 | TriggerZones$ Battlefield | Execute$ D\n\
             SVar:D:DB$ Draw | NumCards$ 1\nSVar:NM:PlayerCountPlayers$HasPropertyisMonarch",
            "condition = Some(Condition::Not(&Condition::IsMonarch(PlayerRel::EachPlayer)))",
        ),
        (
            "Name:OppInitTrig\nManaCost:3 R\nTypes:Enchantment\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckSVar$ I | SVarCompare$ GE1 | TriggerZones$ Battlefield | Execute$ D\n\
             SVar:D:DB$ Draw | NumCards$ 1\nSVar:I:PlayerCountOpponents$HasPropertyhasInitiative",
            "condition = Some(Condition::HasInitiative(PlayerRel::EachOpponent))",
        ),
        (
            "Name:NotMonarchTrig\nManaCost:2 W\nTypes:Enchantment\n\
             T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckSVar$ M | SVarCompare$ GE1 | TriggerZones$ Battlefield | Execute$ D\n\
             SVar:D:DB$ Draw | NumCards$ 1\nSVar:M:Count$Monarch.0.1",
            "condition = Some(Condition::Not(&Condition::IsMonarch(PlayerRel::You)))",
        ),
        (
            "Name:CondDungeonTrig\nManaCost:2 U\nTypes:Enchantment\n\
             T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | Condition$ CompletedDungeon | TriggerZones$ Battlefield | Execute$ D\n\
             SVar:D:DB$ Draw | NumCards$ 1",
            "condition = Some(Condition::CompletedADungeon(PlayerRel::You))",
        ),
    ] {
        let body = read(script);
        assert!(
            body.abilities.iter().any(|a| a.contains(expected)),
            "expected `{expected}` in {:?} for:\n{script}",
            body.abilities
        );
    }

    let crown = read(
        "Name:RegalCrown\nManaCost:3\nTypes:Artifact Equipment\n\
         K:Equip:4:::ReduceCost$ M:This ability costs {3} less to activate if you're the monarch\n\
         SVar:M:Count$Monarch.3.0",
    );
    assert!(
        crown.abilities[0].contains(
            "cost_reduction = Some(CostReduction::If { condition: Condition::IsMonarch(PlayerRel::You), amount: 3 })"
        ),
        "{}",
        crown.abilities[0]
    );
}

#[test]
fn wave21c_monarch_initiative_dungeon_etb_and_refusals() {
    let etb_monarch = read(
        "Name:CrownKnight\nManaCost:2 W\nTypes:Creature Knight\nPT:2/2\n\
         K:etbCounter:P1P1:2:CheckDefinedPlayer$ You.isMonarch:Monarch desc",
    );
    assert_eq!(
        etb_monarch.enter_modifiers,
        [
            "EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: Amount::Fixed(2), condition: Condition::IsMonarch(PlayerRel::You) }"
        ]
    );

    let etb_init = read(
        "Name:InitScout\nManaCost:2 G\nTypes:Creature Scout\nPT:2/2\n\
         K:etbCounter:P1P1:1:Condition$ Initiative:Init desc",
    );
    assert_eq!(
        etb_init.enter_modifiers,
        [
            "EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: Amount::Fixed(1), condition: Condition::HasInitiative(PlayerRel::You) }"
        ]
    );

    let etb_dungeon = read(
        "Name:CryptGuard\nManaCost:3 B\nTypes:Creature\nPT:2/2\n\
         K:etbCounter:P1P1:2:CheckSVar$ DungeonsCompleted$Amount:Dungeon desc",
    );
    assert_eq!(
        etb_dungeon.enter_modifiers,
        [
            "EnterModifier::WithCountersIf { kind: CounterKind::P1P1, count: Amount::Fixed(2), condition: Condition::CompletedADungeon(PlayerRel::You) }"
        ]
    );

    let etb_split = read(
        "Name:CrownHydra\nManaCost:3 G\nTypes:Creature\nPT:1/1\n\
         K:etbCounter:P1P1:Count$Monarch.3.1",
    );
    assert_eq!(etb_split.enter_modifiers.len(), 2);
    assert!(
        etb_split.enter_modifiers[0].contains("Condition::IsMonarch(PlayerRel::You)")
            && etb_split.enter_modifiers[1].contains("Condition::Not(&"),
        "{:?}",
        etb_split.enter_modifiers
    );

    for bad in [
        "Name:BadMostCreatures\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckDefinedPlayer$ Player.withMostTypeCreatureOnly | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadNoResolvingCheckFalse\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | CheckDefinedPlayer$ You.isMonarch | NoResolvingCheck$ False | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadNoResolvingCheckBare\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | NoResolvingCheck$ True | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadActiveDraw\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ Drawn | ValidPlayer$ Player.Active | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadTwoDungeons\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | CheckSVar$ X | SVarCompare$ GE2 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\nSVar:X:DungeonsCompleted$Amount",
        "Name:BadExactOneDungeon\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | CheckSVar$ X | SVarCompare$ EQ1 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\nSVar:X:DungeonsCompleted$Amount",
        "Name:BadExactOnePlayerDungeon\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | CheckSVar$ X | SVarCompare$ EQ1 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1\nSVar:X:PlayerCountPlayers$HasPropertycompletedDungeon",
        "Name:BadEquipNonZeroElse\nManaCost:3\nTypes:Artifact Equipment\n\
         K:Equip:4:::ReduceCost$ M:This ability costs {3} less\nSVar:M:Count$Monarch.3.1",
    ] {
        assert!(refused(bad), "must refuse: {bad}");
    }
}

#[test]
fn wave23c_high_yield_paper_trigger_unlocks_and_refusals() {
    // `AttackerBlocked | ValidCard$ <attacker> | ValidBlocker$ Card.Self` -> `Trigger::BlocksCreature`
    // plus `AtEndOfCombat` delayed bounce remembering `TriggeredAttackerLKICopy`.
    let spider = read(
        "Name:WebSpider\nManaCost:1 G\nTypes:Creature Spider\nPT:1/2\nK:Reach\n\
         T:Mode$ AttackerBlocked | ValidCard$ Creature.withFlying | ValidBlocker$ Card.Self | Execute$ Pump\n\
         SVar:Pump:DB$ Pump | Defined$ Self | NumAtt$ +3",
    );
    assert!(
        spider.abilities[0].contains("Trigger::BlocksCreature(&TRIGGER")
            && spider.statics.contains("KeywordSet::FLYING"),
        "{:?}\n{}",
        spider.abilities,
        spider.statics
    );

    let bounce_wall = read(
        "Name:BounceWall\nManaCost:1 U\nTypes:Creature Wall\nPT:0/4\nK:Defender\n\
         T:Mode$ AttackerBlocked | ValidCard$ Creature | ValidBlocker$ Card.Self | Execute$ Del\n\
         SVar:Del:DB$ DelayedTrigger | Mode$ Phase | Phase$ EndCombat | ValidPlayer$ Player | \
         Execute$ Bounce | RememberObjects$ TriggeredAttackerLKICopy\n\
         SVar:Bounce:DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | Defined$ DelayTriggerRememberedLKI",
    );
    assert!(
        bounce_wall.abilities[0].contains("Trigger::BlocksCreature(&Filter::CREATURE)")
            && bounce_wall.abilities[0]
                .contains("Effect::AtEndOfCombat { about: TargetSpec::EventObject,"),
        "{:?}",
        bounce_wall.abilities
    );

    let implicit_attacker_wall = read(
        "Name:ChillWall\nManaCost:2 U\nTypes:Creature Wall\nPT:0/5\n\
         T:Mode$ AttackerBlocked | ValidBlocker$ Card.Self | Execute$ Pump\n\
         SVar:Pump:DB$ Pump | Defined$ Self | NumDef$ +2",
    );
    assert!(
        implicit_attacker_wall.abilities[0].contains("Trigger::BlocksCreature(&Filter::CREATURE)"),
        "{:?}",
        implicit_attacker_wall.abilities
    );

    // `Drawn | FirstCardInDrawStep$ False` -> `Trigger::DrawsExceptFirst`.
    let bow = read(
        "Name:DrawTax\nManaCost:1 B\nTypes:Creature\nPT:1/1\n\
         T:Mode$ Drawn | ValidCard$ Card.OppOwn | FirstCardInDrawStep$ False | \
         TriggerZones$ Battlefield | Execute$ Dmg\n\
         SVar:Dmg:DB$ DealDamage | ValidTgts$ Any | NumDmg$ 1",
    );
    assert!(
        bow.abilities[0].contains("Trigger::DrawsExceptFirst(PlayerRel::EachOpponent)"),
        "{:?}",
        bow.abilities
    );

    // `CounterAddedOnce | FirstTime$ True` + `+inZoneBattlefield` stripping.
    let brawler = read(
        "Name:CounterBrawler\nManaCost:G W\nTypes:Creature\nPT:0/0\n\
         T:Mode$ CounterAddedOnce | ValidCard$ Permanent.Other+YouCtrl+inZoneBattlefield | \
         TriggerZones$ Battlefield | CounterType$ P1P1 | FirstTime$ True | Execute$ Grow\n\
         SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        brawler.abilities[0].contains("Trigger::CountersPlaced {")
            && brawler.abilities[0].contains("first_this_turn: true"),
        "{:?}",
        brawler.abilities
    );

    // Non-`Phase` trigger `Phase$` gate -> `Condition::TriggerOnly(&Condition::DuringCombat / DuringStep)`.
    let combat_etb = read(
        "Name:CombatVisitor\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Phase$ BeginCombat->EndCombat | Origin$ Any | Destination$ Battlefield | \
         ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        combat_etb.abilities[0].contains("Condition::TriggerOnly(&Condition::DuringCombat)"),
        "{:?}",
        combat_etb.abilities
    );

    let step_etb = read(
        "Name:AttackerStepVisitor\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Phase$ Declare Attackers | Origin$ Any | Destination$ Battlefield | \
         ValidCard$ Card.Self | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        step_etb.abilities[0]
            .contains("Condition::TriggerOnly(&Condition::DuringStep(StepKind::DeclareAttackers))"),
        "{:?}",
        step_etb.abilities
    );

    // `IsPresent2$` composition, Barren Glory (`PresentPlayer$ You | Card.Other | EQ0` + empty hand),
    // Wall of Caltrops (`EventBlockedByOthers`), and Aura `EnchantedBy` -> `Condition::AttachedMatches`.
}

#[test]
fn wave23c_present2_attached_and_block_pairs() {
    let art_ench = read(
        "Name:DualCheck\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | \
         IsPresent$ Artifact.YouCtrl | IsPresent2$ Enchantment.YouCtrl | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        art_ench.abilities[0]
            .contains("Condition::All(&[Condition::ControlCount(&Filter::YOUR_ARTIFACT, 1),")
            && art_ench.statics.contains("Filter::ENCHANTMENT"),
        "{:?}\n{}",
        art_ench.abilities,
        art_ench.statics
    );

    let empty_board_win = read(
        "Name:BarrenWin\nManaCost:4 W W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | \
         IsPresent$ Card.Other | PresentZone$ Battlefield | PresentPlayer$ You | PresentCompare$ EQ0 | \
         IsPresent2$ Card | PresentZone2$ Hand | PresentPlayer2$ You | PresentCompare2$ EQ0 | Execute$ W\n\
         SVar:W:DB$ WinsGame | Defined$ You",
    );
    assert!(
        empty_board_win.abilities[0]
            .contains("Condition::All(&[Condition::BattlefieldCountAtMost(")
            && empty_board_win.abilities[0].contains("Condition::HandSizeAtMost(0)])"),
        "{:?}",
        empty_board_win.abilities
    );

    let caltrops = read(
        "Name:WallBand\nManaCost:1 W\nTypes:Creature Goblin\nPT:2/1\n\
         T:Mode$ AttackerBlocked | ValidCard$ Creature | ValidBlocker$ Card.Self | Execute$ Band | \
         IsPresent$ Creature.Goblin+Other+sharesBlockingAssignmentWith | \
         IsPresent2$ Creature.nonGoblin+sharesBlockingAssignmentWith | PresentCompare2$ EQ0\n\
         SVar:Band:DB$ Pump | Defined$ Self | KW$ Banding",
    );
    assert!(
        caltrops.abilities[0].contains("Trigger::BlocksCreature(&Filter::CREATURE)")
            && caltrops.abilities[0].contains("Condition::EventBlockedByOthers {"),
        "{:?}",
        caltrops.abilities
    );

    let aura_check = read(
        "Name:WebAura\nManaCost:2 G\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | \
         IsPresent$ Creature.EnchantedBy+powerGE4 | Execute$ Sac\n\
         SVar:Sac:DB$ Sacrifice",
    );
    assert!(
        aura_check
            .abilities
            .iter()
            .any(|a| a.contains("Condition::AttachedMatches(&CHECK")),
        "{:?}\n{}",
        aura_check.abilities,
        aura_check.statics
    );

    // `Blocks | ValidBlocked$ Creature`, paired `Blocks` + `AttackerBlocked` in both orders,
    // and `Blocks(Self, Creature)` + `Blocks(Creature, Self, Secondary)`.
}

#[test]
fn wave23c_block_pair_triggers() {
    let lone_block = read(
        "Name:SnowBlocker\nManaCost:3 R\nTypes:Creature Goblin\nPT:1/1\n\
         T:Mode$ Blocks | ValidCard$ Card.Self | ValidBlocked$ Creature | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        lone_block.abilities[0].contains("Trigger::Blocks(&Filter::This)"),
        "{:?}",
        lone_block.abilities
    );

    let blocks_first = read(
        "Name:KavuPair\nManaCost:3 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Blocks | ValidCard$ Card.Self | ValidBlocked$ Creature.Black | Execute$ P\n\
         T:Mode$ AttackerBlocked | ValidCard$ Card.Self | ValidBlocker$ Creature.Black | Secondary$ True | Execute$ P\n\
         SVar:P:DB$ Pump | Defined$ Self | NumAtt$ +2 | NumDef$ +2",
    );
    assert_eq!(blocks_first.abilities.len(), 1);
    assert!(
        blocks_first.abilities[0].contains("Trigger::BlocksOrBecomesBlockedByOneOrMore(&TRIGGER"),
        "{:?}",
        blocks_first.abilities
    );

    let blocked_first = read(
        "Name:WizardPair\nManaCost:1 R\nTypes:Creature\nPT:2/1\n\
         T:Mode$ AttackerBlocked | ValidCard$ Card.Self | ValidBlocker$ Wizard | Execute$ P\n\
         T:Mode$ Blocks | ValidCard$ Card.Self | ValidBlocked$ Wizard | Secondary$ True | Execute$ P\n\
         SVar:P:DB$ Pump | Defined$ Self | NumDef$ +2",
    );
    assert_eq!(blocked_first.abilities.len(), 1);
    assert!(
        blocked_first.abilities[0].contains("Trigger::BlocksOrBecomesBlockedByOneOrMore(&TRIGGER"),
        "{:?}",
        blocked_first.abilities
    );

    let block_either = read(
        "Name:CadetPair\nManaCost:R\nTypes:Creature\nPT:2/1\n\
         T:Mode$ Blocks | ValidCard$ Card.Self | ValidBlocked$ Creature | Execute$ D\n\
         T:Mode$ Blocks | ValidCard$ Creature | ValidBlocked$ Card.Self | Secondary$ True | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert_eq!(block_either.abilities.len(), 1);
    assert!(
        block_either.abilities[0]
            .contains("Trigger::BlocksOrBecomesBlockedByOneOrMore(&Filter::CREATURE)"),
        "{:?}",
        block_either.abilities
    );

    // `BecomesTarget | ValidTarget$ Card.AttachedBy`, `ChangesZone | Card.Self | TriggerController$ TriggeredCardController`,
    // zoned `SpellCast` without `ValidCard$`, and `DamageDoneOnce | ValidSource$ Card | ValidTarget$ Opponent`.
}

#[test]
fn wave23c_attached_target_self_dies_and_refusals() {
    let attached_target = read(
        "Name:CageAura\nManaCost:1 U\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.AttachedBy | TriggerZones$ Battlefield | Execute$ Sac\n\
         SVar:Sac:DB$ Sacrifice",
    );
    assert!(
        attached_target
            .abilities
            .iter()
            .any(|a| a.contains("Trigger::EnchantedBecomesTarget")),
        "{:?}",
        attached_target.abilities
    );

    let self_dies_ctrl = read(
        "Name:SelfDiesCtrl\nManaCost:2 B\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.Self | \
         TriggerController$ TriggeredCardController | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    );
    assert!(
        self_dies_ctrl.abilities[0].contains("Trigger::Dies(&Filter::This)"),
        "{:?}",
        self_dies_ctrl.abilities
    );

    let any_spell_cast = read(
        "Name:AnySpellCast\nManaCost:1 B\nTypes:Creature\nPT:3/3\n\
         T:Mode$ SpellCast | TriggerZones$ Battlefield | Execute$ Shrink\n\
         SVar:Shrink:DB$ Pump | Defined$ Self | NumAtt$ -1 | NumDef$ -1",
    );
    assert!(
        any_spell_cast.abilities[0].contains("Trigger::SpellCast(&Filter::Any)"),
        "{:?}",
        any_spell_cast.abilities
    );

    let opp_dmg_card = read(
        "Name:DmgWatcher\nManaCost:R R R\nTypes:Creature\nPT:1/1\n\
         T:Mode$ DamageDoneOnce | ValidSource$ Card | ValidTarget$ Opponent | \
         TriggerZones$ Battlefield | Execute$ Grow\n\
         SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        opp_dmg_card.abilities[0].contains("Trigger::PlayerDealtDamage(PlayerRel::EachOpponent)"),
        "{:?}",
        opp_dmg_card.abilities
    );

    // Refusals: `FirstCardInDrawStep$ True`, `Number$` + `FirstCardInDrawStep$`,
    // `Phase$ Main1,Main2` / `Untap`, non-Barren-Glory `PresentPlayer$ You`, lone filtered `Blocks`,
    // non-self `ChangesZone.TriggerController` and `CounterAddedOnce` non-battlefield `inZone`.
    for bad in [
        "Name:BadFirstDrawTrue\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ Drawn | ValidCard$ Card.YouOwn | FirstCardInDrawStep$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadDrawNumAndFirst\nManaCost:2 U\nTypes:Enchantment\n\
         T:Mode$ Drawn | ValidCard$ Card.OppOwn | Number$ 2 | FirstCardInDrawStep$ False | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadMainPhase\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Land.YouCtrl | Phase$ Main1,Main2 | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadUntapPhase\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Untaps | Phase$ Untap | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadPresentPlayerWhite\nManaCost:3 W\nTypes:Creature\nPT:3/4\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | IsPresent$ Creature.White | PresentZone$ Battlefield | PresentPlayer$ You | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadLoneFilteredBlock\nManaCost:3 W\nTypes:Creature\nPT:3/3\n\
         T:Mode$ Blocks | ValidCard$ Card.Self | ValidBlocked$ Creature.Black | Execute$ P\n\
         SVar:P:DB$ Pump | Defined$ Self | NumAtt$ +1 | NumDef$ +2",
        "Name:BadEnchantedTrigCtrl\nManaCost:1 B\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.EnchantedBy | TriggerController$ TriggeredCardController | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadCounterZone\nManaCost:1 G\nTypes:Creature\nPT:1/1\n\
         T:Mode$ CounterAddedOnce | ValidCard$ Card.YouOwn+inZoneGraveyard | CounterType$ P1P1 | FirstTime$ True | TriggerZones$ Battlefield | Execute$ D\n\
         SVar:D:DB$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn targeted_battlefield_two_piles_destroys_every_object_in_the_chosen_pile() {
    let script = "Name:Pile Doom\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ TwoPiles | ValidTgts$ Player | Separator$ You | ChosenPile$ Chosen | ValidCards$ Creature | Zone$ Battlefield\n\
         SVar:Chosen:DB$ Destroy | Defined$ Remembered | NoRegen$ True";
    let piles = read(script);
    let ability = &piles.abilities[0];
    assert!(
        ability.contains("TargetReq::one(TargetSpec::AnyPlayer)")
            && ability.contains("Effect::SeparateIntoTwoPiles {")
            && ability.contains("separator: PlayerRel::You")
            && ability.contains("pile_chooser: PlayerRel::Chosen")
            && ability.contains("chosen_pile: &[Effect::RepeatEachObject {")
            && ability.contains("only_found: true")
            && ability.contains("Effect::destroy_no_regen(TargetSpec::EventObject)"),
        "{ability}"
    );
    assert!(
        piles
            .statics
            .contains("Filter::ControlledBy(PlayerRel::Chosen)"),
        "{}",
        piles.statics
    );

    let regenerable = read(&script.replace("NoRegen$ True", "NoRegen$ False"));
    assert!(
        regenerable.abilities[0].contains("Effect::destroy(TargetSpec::EventObject)"),
        "{}",
        regenerable.abilities[0]
    );
    assert!(refused(
        &script.replace("Separator$ You", "Separator$ Opponent")
    ));
    assert!(refused(&script.replace(
        "SVar:Chosen:DB$ Destroy | Defined$ Remembered | NoRegen$ True",
        "SVar:Chosen:DB$ Destroy | Defined$ Targeted | NoRegen$ True"
    )));
}

#[test]
fn post_blocker_text_is_checked_against_spell_timing() {
    let script = "Name:Combat Coin\nManaCost:1 R\nTypes:Instant\n\
         Text:Cast CARDNAME only during combat after blockers are declared.\n\
         A:SP$ FlipCoin | ValidTgts$ Creature | WinSubAbility$ Pump | LoseSubAbility$ Draw | ActivationPhases$ Declare Blockers->EndCombat | ActivationAfterBlockers$ True\n\
         SVar:Pump:DB$ Pump | Defined$ Targeted | NumAtt$ +1 | NumDef$ +1 | SubAbility$ Draw\n\
         SVar:Draw:DB$ Draw";
    let coin = read(script);
    let ability = &coin.abilities[0];
    assert!(
        ability.contains("Condition::InCombatAfterBlockers")
            && ability.contains("Effect::FlipCoin {")
            && ability.contains("Effect::PumpTarget {")
            && ability.contains("TargetReq::one(TargetSpec::Object(&Filter::CREATURE))"),
        "{ability}"
    );
    assert_eq!(
        ability.matches("Condition::InCombatAfterBlockers").count(),
        1
    );

    assert!(refused(&script.replace(
        "ActivationPhases$ Declare Blockers->EndCombat",
        "ActivationPhases$ BeginCombat->EndCombat"
    )));
    assert!(refused(&script.replace(
        "ActivationPhases$ Declare Blockers->EndCombat | ",
        ""
    )));
    assert!(refused(&script.replace(
        "Text:Cast CARDNAME only during combat after blockers are declared.",
        "Text:Cast CARDNAME only before combat."
    )));
}

fn cg_test_cats() -> SubtypeCatalogs {
    let mut c = cats();
    for s in ["Cyclops", "Beast", "Zombie", "Angel", "Human", "Rogue"] {
        c.creature.push(s.into());
    }
    for s in ["Aura", "Role"] {
        c.enchantment.push(s.into());
    }
    c.artifact.push("Treasure".into());
    c.normalize();
    c
}

fn cg_test_tokens() -> TokenLookup {
    TokenLookup::held(&[
        (
            "g_4_4_beast_trample",
            "Name:Beast\nTypes:Creature Beast\nColors:green\nPT:4/4\nK:Trample",
        ),
        (
            "walker",
            "Name:Walker\nTypes:Creature Zombie\nColors:black\nPT:2/2",
        ),
        (
            "role_monster",
            "Name:Monster\nTypes:Enchantment Aura Role\nK:Enchant:Creature\n\
             S:Mode$ Continuous | Affected$ Creature.EnchantedBy | AddPower$ 1 | AddToughness$ 1 | AddKeyword$ Trample",
        ),
        (
            "smoke_blessing",
            "Name:Smoke Blessing\nTypes:Enchantment Aura\nColors:red\nK:Enchant:Creature\n\
             T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Graveyard | ValidCard$ Card.EnchantedBy | Execute$ TrigDamage\n\
             SVar:TrigDamage:DB$ DealDamage | Defined$ TriggeredCardController | DamageSource$ TriggeredCard | NumDmg$ 1 | SubAbility$ DBTreasure\n\
             SVar:DBTreasure:DB$ Token | TokenScript$ c_a_treasure_sac",
        ),
        (
            "c_a_treasure_sac",
            "Name:Treasure\nTypes:Artifact Treasure\n\
             A:AB$ Mana | Cost$ T Sac<1/CARDNAME/this token> | Produced$ Any",
        ),
    ])
}

fn cg_read(text: &str) -> CardBody {
    let parsed = parse(text);
    let c = cg_test_cats();
    let t = cg_test_tokens();
    transcode(&parsed, &c, Some(&t)).unwrap_or_else(|| {
        panic!(
            "should be read in full, refused: {:?}",
            refusal_reason(&parsed, &c, Some(&t))
        )
    })
}

fn cg_refused(text: &str) -> bool {
    let parsed = parse(text);
    let c = cg_test_cats();
    let t = cg_test_tokens();
    transcode(&parsed, &c, Some(&t)).is_none()
}

#[test]
fn cg_destroy_defined_and_countered_source() {
    let dread = cg_read(
        "Name:Dread\nManaCost:3 B B B\nTypes:Creature Elemental Incarnation\nPT:6/6\n\
         T:Mode$ DamageDone | ValidSource$ Creature.inZoneBattlefield | ValidTarget$ You | Execute$ TrigDestroy | TriggerZones$ Battlefield\n\
         SVar:TrigDestroy:DB$ Destroy | Defined$ TriggeredSourceLKICopy",
    );
    assert!(
        dread.abilities[0].contains("Effect::destroy(TargetSpec::EventObject)"),
        "{:?}",
        dread.abilities
    );
    assert!(cg_refused(
        "Name:LilianasTalentProxy\nManaCost:B B\nTypes:Enchantment Aura\nK:Enchant:Planeswalker\n\
         T:Mode$ DamageDone | ValidSource$ Creature.inZoneBattlefield | ValidTarget$ Planeswalker.EnchantedBy | Execute$ TrigDestroy | TriggerZones$ Battlefield\n\
         SVar:TrigDestroy:DB$ Destroy | Defined$ TriggeredSourceLKICopy"
    ));

    let sentry = cg_read(
        "Name:Loyal Sentry\nManaCost:W\nTypes:Creature Human Soldier\nPT:1/1\n\
         T:Mode$ AttackerBlocked | ValidCard$ Creature | ValidBlocker$ Card.Self | Execute$ TrigDestroy\n\
         SVar:TrigDestroy:DB$ Destroy | Defined$ TriggeredAttackerLKICopy & Self",
    );
    assert!(
        sentry.abilities[0].contains("Effect::destroy(TargetSpec::EventObject)")
            && sentry.abilities[0].contains("Effect::destroy(TargetSpec::ThisObject)"),
        "{:?}",
        sentry.abilities
    );

    let quiet = cg_read(
        "Name:Quiet Disrepair\nManaCost:1 G\nTypes:Enchantment Aura\nK:Enchant:Artifact,Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | Execute$ TrigCharm | TriggerZones$ Battlefield\n\
         SVar:TrigCharm:DB$ Charm | Choices$ Destroy,GainLife\n\
         SVar:Destroy:DB$ Destroy | Defined$ Enchanted\n\
         SVar:GainLife:DB$ GainLife | LifeAmount$ 2",
    );
    assert!(
        quiet.abilities[1].contains(
            "Effect::DestroyAll { filter: &Filter::AttachedToBySource, no_regen: false }"
        ),
        "{:?}",
        quiet.abilities
    );
    assert!(cg_refused(
        "Name:SpinalGraftProxy\nManaCost:1 B\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.AttachedBy | TriggerZones$ Battlefield | Execute$ TrigDestroy\n\
         SVar:TrigDestroy:DB$ Destroy | Defined$ TriggeredTargetLKICopy | NoRegen$ True"
    ));

    let depressurize = cg_read(
        "Name:Depressurize\nManaCost:1 B\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ -3 | SubAbility$ DBDestroy\n\
         SVar:DBDestroy:DB$ Destroy | Defined$ Targeted.powerLE0",
    );
    assert!(
        depressurize.abilities[0].contains("Effect::IfTargetMatches")
            && depressurize.statics.contains("Filter::PowerAtMost(0)"),
        "{:?}\n{}",
        depressurize.abilities,
        depressurize.statics
    );

    let eye_gouge = cg_read(
        "Name:Eye Gouge\nManaCost:B\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ -1 | NumDef$ -1 | IsCurse$ True | SubAbility$ DBDestroy\n\
         SVar:DBDestroy:DB$ Destroy | Defined$ ParentTarget | ConditionDefined$ ParentTarget | ConditionPresent$ Cyclops",
    );
    assert!(
        eye_gouge.abilities[0].contains("Effect::IfTargetMatches")
            && eye_gouge.statics.contains("subtypes::creature::CYCLOPS"),
        "{:?}\n{}",
        eye_gouge.abilities,
        eye_gouge.statics
    );

    let ouphe = cg_read(
        "Name:Ouphe Vandals\nManaCost:2 G\nTypes:Creature Ouphe Rogue\nPT:2/2\n\
         A:AB$ Counter | Cost$ G Sac<1/CARDNAME> | TargetType$ Activated | ValidTgts$ Artifact | SubAbility$ DBDestroy | RememberCountered$ True\n\
         SVar:DBDestroy:DB$ Destroy | Defined$ Remembered | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        ouphe.abilities[0].contains("Effect::CounterTargetAbility")
            && ouphe.abilities[0].contains("Effect::DestroyCounteredAbilitySource"),
        "{:?}",
        ouphe.abilities
    );
    assert!(cg_refused(
        "Name:BadOupheNoRegen\nManaCost:2 G\nTypes:Creature Ouphe\nPT:2/2\n\
         A:AB$ Counter | Cost$ G Sac<1/CARDNAME> | TargetType$ Activated | ValidTgts$ Artifact | SubAbility$ DBDestroy | RememberCountered$ True\n\
         SVar:DBDestroy:DB$ Destroy | Defined$ Remembered | NoRegen$ True | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True"
    ));
}

#[test]
fn cg_player_static_zones_and_repeat_targeted_tokens() {
    let druid = cg_read(
        "Name:Druid Class\nManaCost:1 G\nTypes:Enchantment Class\n\
         K:Class:2:2 G:AddStaticAbility$ SLandPlay\n\
         SVar:SLandPlay:Mode$ Continuous | Affected$ You | AdjustLandPlays$ 1 | Secondary$ True",
    );
    assert!(
        druid.abilities.iter().any(|a| {
            a.contains("Modifier::ExtraLandDrops(1)")
                && a.contains("Condition::ClassLevelAtLeast(2)")
        }),
        "{:?}",
        druid.abilities
    );

    let untouchable = cg_read(
        "Name:I Am Untouchable\nManaCost:no cost\nTypes:Ongoing Scheme\n\
         S:Mode$ Continuous | EffectZone$ Command | Affected$ You,Permanent.YouCtrl | AddKeyword$ Hexproof",
    );
    assert!(
        untouchable.abilities.iter().any(|a| {
            a.contains("Modifier::PlayerHexproof { who: PlayerRel::You }")
                && a.contains("ZoneRef::Command")
        }) && untouchable.abilities.iter().any(|a| {
            a.contains("Modifier::AddKeyword(KeywordSet::HEXPROOF)")
                && a.contains("ZoneRef::Command")
        }),
        "{:?}",
        untouchable.abilities
    );

    let brutes = cg_read(
        "Name:Become Brutes\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Pump | TargetMin$ 1 | KW$ Haste | TargetMax$ 2 | ValidTgts$ Creature | SubAbility$ DBRepeat\n\
         SVar:DBRepeat:DB$ RepeatEach | DefinedCards$ Targeted | Zone$ Battlefield | RepeatSubAbility$ DBToken | ChangeZoneTable$ True\n\
         SVar:DBToken:DB$ Token | TokenScript$ role_monster | AttachedTo$ Remembered",
    );
    assert!(
        brutes.abilities[0].contains("Effect::ForEachTarget")
            && brutes.abilities[0].contains("Effect::CreateTokenAttached")
            && brutes.abilities[0].contains("AttachHost::Spec(TargetSpec::EventObject)"),
        "{:?}",
        brutes.abilities
    );

    let smoke = cg_read(
        "Name:Smoke Spirits Aid\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ RepeatEach | ChangeZoneTable$ True | DefinedCards$ Targeted | RepeatSubAbility$ DBToken | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ X\n\
         SVar:DBToken:DB$ Token | TokenScript$ smoke_blessing | AttachedTo$ Remembered\n\
         SVar:X:Count$xPaid",
    );
    assert!(
        smoke.abilities[0].contains("TargetReq::up_to_x")
            && smoke.abilities[0].contains("Effect::ForEachTarget")
            && smoke.abilities[0].contains("Effect::CreateTokenAttached"),
        "{:?}",
        smoke.abilities
    );

    assert!(cg_refused(
        "Name:BadRepeatGraveyardTokens\nManaCost:6 G G\nTypes:Creature Elephant\nPT:9/9\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigDestroy\n\
         SVar:TrigDestroy:DB$ Destroy | TargetMin$ 0 | TargetMax$ 3 | ValidTgts$ Permanent.nonCreature | SubAbility$ MakeTokens\n\
         SVar:MakeTokens:DB$ RepeatEach | RepeatSubAbility$ DBToken | DefinedCards$ Targeted | ChangeZoneTable$ True\n\
         SVar:DBToken:DB$ Token | ConditionDefined$ Remembered | ConditionPresent$ Card.inRealZoneExile | TokenScript$ walker | TokenOwner$ RememberedController"
    ));
}

#[test]
fn cg_remember_sacrificed_followups() {
    let garruk = cg_read(
        "Name:GarrukProxy\nManaCost:3 B B\nTypes:Legendary Planeswalker Garruk\nLoyalty:5\n\
         A:AB$ Sacrifice | Cost$ SubCounter<2/LOYALTY> | Planeswalker$ True | SacValid$ Creature | Defined$ Player | RememberSacrificed$ True | SubAbility$ DBToken\n\
         SVar:DBToken:DB$ Token | TokenScript$ g_4_4_beast_trample | TokenOwner$ You | ConditionDefined$ Remembered | ConditionPresent$ Creature.YouCtrl | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        garruk.abilities[0].contains("Effect::CaptureAffected")
            && garruk.abilities[0].contains("ThisWay::SacrificedCount"),
        "{:?}",
        garruk.abilities
    );

    let tevesh = cg_read(
        "Name:TeveshProxy\nManaCost:4 B\nTypes:Legendary Planeswalker Szat\nLoyalty:4\n\
         A:AB$ Sacrifice | Cost$ AddCounter<1/LOYALTY> | Planeswalker$ True | SacValid$ Creature.Other,Planeswalker.Other | Optional$ True | RememberSacrificed$ True | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | Defined$ You | NumCards$ 2 | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | SubAbility$ DBDraw2\n\
         SVar:DBDraw2:DB$ Draw | Defined$ You | NumCards$ 1 | ConditionDefined$ Remembered | ConditionPresent$ Card.IsCommander | ConditionCompare$ GE1",
    );
    assert!(
        tevesh.abilities[0].contains("Condition::CapturedMatches")
            && tevesh.abilities[0].contains("Effect::draw(2)")
            && tevesh.abilities[0].contains("Effect::draw(1)"),
        "{:?}",
        tevesh.abilities
    );

    let lucille = cg_read(
        "Name:Lucille\nManaCost:1 B\nTypes:Legendary Artifact Equipment\n\
         T:Mode$ Attacks | ValidCard$ Card.EquippedBy | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | Defined$ TriggeredDefendingPlayer | SacValid$ Creature | Amount$ 1 | RememberSacrificed$ True | SubAbility$ DBToken\n\
         SVar:DBToken:DB$ Token | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | TokenScript$ walker | TokenOwner$ You | LockTokenScript$ True | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         K:Equip:4",
    );
    assert!(
        lucille.abilities[1].contains("PlayerRel::DefendingPlayer")
            && lucille.abilities[1].contains("Effect::CaptureAffected"),
        "{:?}",
        lucille.abilities
    );

    assert!(cg_refused(
        "Name:BurnTogetherProxy\nManaCost:R\nTypes:Sorcery Adventure\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | RememberObjects$ ThisTargetedCard | SubAbility$ DBDamage\n\
         SVar:DBDamage:DB$ DealDamage | ValidTgts$ Any | DamageSource$ ParentTarget | NumDmg$ X | TargetUnique$ True | SubAbility$ DBSac\n\
         SVar:DBSac:DB$ SacrificeAll | Defined$ Remembered | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:ParentTargeted$CardPower"
    ));
}

#[test]
fn cg_damage_life_prevention_and_up_to_x_unlocks() {
    // 1. `effect DamageDone` -> Aura prevention dispatch fallback (`Prismatic Ward`, `Heart of Light`, `Sandskin`).
    let prismatic = read(
        "Name:Prismatic Ward\nManaCost:1 W\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         K:ETBReplacement:Other:ChooseColor\n\
         SVar:ChooseColor:DB$ ChooseColor | Defined$ You\n\
         R:Event$ DamageDone | ActiveZones$ Battlefield | Prevent$ True | ValidTarget$ Creature.EnchantedBy | ValidSource$ Card.ChosenColor",
    );
    let prismatic_all = format!("{}\n{}", prismatic.abilities.join("\n"), prismatic.statics);
    assert!(
        prismatic_all.contains("Modifier::PreventDamageFrom")
            && prismatic_all.contains("ChosenColor"),
        "{prismatic_all}"
    );

    let heart = read(
        "Name:Heart of Light\nManaCost:2 W\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         R:Event$ DamageDone | Prevent$ True | ValidTarget$ Creature.EnchantedBy\n\
         R:Event$ DamageDone | Prevent$ True | ValidSource$ Creature.EnchantedBy | Secondary$ True",
    );
    let heart_all = heart.abilities.join("\n");
    assert!(
        heart_all.contains("Modifier::PreventDamageFrom")
            && heart_all.contains("Modifier::PreventAllDamageFromIt"),
        "{heart_all}"
    );

    let sandskin = read(
        "Name:Sandskin\nManaCost:2 W\nTypes:Enchantment Aura\nK:Enchant:Creature\n\
         R:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidTarget$ Creature.EnchantedBy\n\
         R:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidSource$ Creature.EnchantedBy | Secondary$ True",
    );
    let sandskin_all = sandskin.abilities.join("\n");
    assert!(
        sandskin_all.contains("Modifier::PreventCombatDamageFrom")
            && sandskin_all.contains("Modifier::PreventDamageFromIt"),
        "{sandskin_all}"
    );

    // 2. `DealDamage.TargetMin` (`Crackle with Power`, `The Rollercrusher Ride`).
    let crackle = read(
        "Name:Crackle with Power\nManaCost:X X X R R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | TargetMin$ 0 | TargetMax$ X | NumDmg$ Y\n\
         SVar:X:Count$xPaid\nSVar:Y:SVar$X/Times.5",
    );
    assert!(
        crackle.abilities[0].contains("TargetReq::up_to_x(TargetSpec::AnyTarget)")
            && crackle.abilities[0].contains("Amount::Times { base: &Amount::X, factor: 5 }"),
        "{}",
        crackle.abilities[0]
    );

    let rollercrusher = read(
        "Name:The Rollercrusher Ride\nManaCost:X 2 R\nTypes:Legendary Enchantment\n\
         R:Event$ DamageDone | Delirium$ True | ActiveZones$ Battlefield | ValidSource$ Card.YouCtrl,Emblem.YouCtrl | ValidTarget$ Permanent,Player | IsCombat$ False | ReplaceWith$ DamageReplace\n\
         SVar:DamageReplace:DB$ ReplaceEffect | VarName$ DamageAmount | VarValue$ ReplaceCount$DamageAmount/Twice\n\
         T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | Execute$ TrigDealDamage\n\
         SVar:TrigDealDamage:DB$ DealDamage | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ X | NumDmg$ X\n\
         SVar:X:Count$xPaid",
    );
    assert!(
        rollercrusher.abilities[1]
            .contains("TargetReq::up_to_x(TargetSpec::Object(&Filter::CREATURE))")
            && rollercrusher.abilities[1].contains("amount: Amount::X"),
        "{:?}",
        rollercrusher.abilities
    );
}

#[test]
fn cg_damage_life_damage_all_and_memory_unlocks() {
    // 3. `DamageAll` unlocks (`Draconic Intervention`, `Dwarven Catapult`, `Vincent, Vengeful Atoner`).
    let draconic = read(
        "Name:Draconic Intervention\nManaCost:2 R R\nTypes:Sorcery\n\
         A:SP$ DamageAll | Cost$ 2 R R ExileFromGrave<1/Instant;Sorcery> | NumDmg$ X | ValidCards$ Creature.nonGoblin | RememberDamaged$ True | ReplaceDyingDefined$ Remembered | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True | SubAbility$ DBChange\n\
         SVar:DBChange:DB$ ChangeZone | Origin$ Stack | Destination$ Exile\n\
         SVar:X:Exiled$CardManaCost",
    );
    assert!(
        draconic.abilities[0]
            .contains("TotalManaValueInZone { zone: ZoneSel::LinkedExile, filter: &Filter::Any }")
            && draconic.abilities[0].contains("Effect::ExileDamagedThisWayIfDies"),
        "{}",
        draconic.abilities[0]
    );

    let catapult = read(
        "Name:Dwarven Catapult\nManaCost:X R\nTypes:Instant\n\
         A:SP$ DamageAll | ValidTgts$ Opponent | ValidCards$ Creature | NumDmg$ Z\n\
         SVar:X:Count$xPaid\n\
         SVar:Y:Count$Valid Creature.TargetedPlayerCtrl\n\
         SVar:Z:SVar$X/DivideEvenlyDown.Y",
    );
    assert!(
        catapult.abilities[0].contains("Effect::DealDamageEvenlyToFilter")
            && catapult.abilities[0].contains("TargetReq::one(TargetSpec::AnyOpponent)"),
        "{}",
        catapult.abilities[0]
    );

    let vincent = read(
        "Name:Vincent, Vengeful Atoner\nManaCost:2 R\nTypes:Legendary Creature Assassin\nPT:3/3\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Opponent | CombatDamage$ True | Execute$ TrigDmg\n\
         SVar:TrigDmg:DB$ DamageAll | ValidPlayers$ OppNonTriggeredTarget | NumDmg$ X | ConditionCheckSVar$ Y | ConditionSVarCompare$ GE7\n\
         SVar:X:TriggerCount$DamageAmount\n\
         SVar:Y:Count$CardPower",
    );
    assert!(
        vincent.abilities[0].contains("PlayerRel::OtherOpponents")
            && vincent.abilities[0].contains("Condition::AmountAtLeast(Amount::SourcePower, 7)"),
        "{}",
        vincent.abilities[0]
    );

    // 4. `DamageMemory` (`Minion of Leshrac`, `Mishra's War Machine`).
    let minion = read(
        "Name:Minion of Leshrac\nManaCost:4 B B B\nTypes:Creature Demon Minion\nPT:5/5\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigDmg\n\
         SVar:TrigDmg:DB$ DealDamage | Defined$ You | NumDmg$ 5 | UnlessCost$ Sac<1/Creature.Other/other> | RememberDamaged$ True | UnlessPayer$ TriggeredPlayer | UnlessResolveSubs$ WhenNotPaid | SubAbility$ DBTap\n\
         SVar:DBTap:DB$ Tap | Defined$ Self | ConditionPlayerDefined$ Remembered | ConditionPlayerContains$ You | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        minion.abilities[0].contains("ThisWay::DamageDealtToYou")
            && minion.abilities[0].contains("Effect::TapSelf"),
        "{}",
        minion.abilities[0]
    );

    let mishra = read(
        "Name:Mishra's War Machine\nManaCost:7\nTypes:Artifact Creature Juggernaut\nPT:5/5\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigDealDamage\n\
         SVar:TrigDealDamage:DB$ DealDamage | Defined$ You | NumDmg$ 3 | UnlessPayer$ You | UnlessCost$ Discard<1/Card> | RememberDamaged$ True | SubAbility$ DBTap\n\
         SVar:DBTap:DB$ Tap | ConditionPlayerDefined$ Remembered | ConditionPlayerContains$ You | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
    );
    assert!(
        mishra.abilities[0].contains("ThisWay::DamageDealtToYou")
            && mishra.abilities[0].contains("Effect::TapSelf"),
        "{}",
        mishra.abilities[0]
    );
}

#[test]
fn cg_damage_life_triggers_life_and_refusal_guards() {
    // 5. `DealDamage`, `LoseLife`, `GainLife` verified unlocks.
    let haunting = read(
        "Name:Haunting Wind\nManaCost:3 B\nTypes:Enchantment\n\
         T:Mode$ AbilityCast | ValidCard$ Artifact | ValidSA$ Activated.!hasTapCost | TriggerZones$ Battlefield | Execute$ TrigDamage\n\
         T:Mode$ Taps | ValidCard$ Artifact | TriggerZones$ Battlefield | Execute$ TrigDamage | Secondary$ True\n\
         SVar:TrigDamage:DB$ DealDamage | Defined$ TriggeredCardController | NumDmg$ 1",
    );
    assert!(
        haunting.abilities[0].contains("PlayerRel::ControllerOfEvent")
            && haunting.abilities[1].contains("PlayerRel::ControllerOfEvent"),
        "{:?}",
        haunting.abilities
    );

    let dread_defiler = read(
        "Name:Dread Defiler\nManaCost:6 B\nTypes:Creature Eldrazi\nPT:6/8\n\
         A:AB$ LoseLife | Cost$ 3 C ExileFromGrave<1/Creature> | LifeAmount$ X | ValidTgts$ Opponent\n\
         SVar:X:Exiled$CardPower",
    );
    assert!(
        dread_defiler.abilities[0].contains("Amount::SacrificedPower"),
        "{}",
        dread_defiler.abilities[0]
    );

    let tainted_sigil = read(
        "Name:Tainted Sigil\nManaCost:1 W B\nTypes:Artifact\n\
         A:AB$ GainLife | Cost$ T Sac<1/CARDNAME> | LifeAmount$ X\n\
         SVar:X:PlayerCountPlayers$LifeLostThisTurn",
    );
    assert!(
        tainted_sigil.abilities[0].contains("Amount::LifeLostThisTurn(PlayerRel::EachPlayer)"),
        "{}",
        tainted_sigil.abilities[0]
    );

    let batwing = read(
        "Name:Batwing Brume\nManaCost:1 WB\nTypes:Instant\n\
         A:SP$ Fog | ConditionManaSpent$ W | SubAbility$ BatwingRepeat\n\
         SVar:BatwingRepeat:DB$ RepeatEach | RepeatPlayers$ Player | RepeatSubAbility$ BatwingLoseLife\n\
         SVar:BatwingLoseLife:DB$ LoseLife | LifeAmount$ X | Defined$ Remembered | ConditionManaSpent$ B\n\
         SVar:X:PlayerCountRemembered$Valid Creature.YouCtrl+attacking",
    );
    assert!(
        batwing.abilities[0].contains("ManaColorSpentToCast(ManaColor::White)")
            && batwing.abilities[0].contains("ManaColorSpentToCast(ManaColor::Black)")
            && batwing.abilities[0].contains("Filter::ATTACKING_CREATURE"),
        "{}",
        batwing.abilities[0]
    );

    // Damage to an opponent and to their creatures stands as two parts of one
    // sentence; the engine deals them as one event (`damage_together`).
    let pair = read(
        "Name:SimoonPlayerPairLike\nManaCost:R G\nTypes:Instant\n\
         A:SP$ DamageAll | NumDmg$ 1 | ValidTgts$ Opponent | ValidPlayers$ Targeted | ValidCards$ Creature",
    );
    assert!(
        pair.abilities[0].contains(
            "&[Effect::DealDamage { amount: Amount::Fixed(1), \
             target: TargetSpec::Player(PlayerRel::Chosen) }, \
             Effect::DealDamageEach { amount: Amount::Fixed(1), filter: &EACH1 }]"
        ),
        "{}",
        pair.abilities[0]
    );

    // 6. Honest refusal boundaries (zero unsafe approximations).
    for bad in [
        // Spell-cost grave exile does NOT populate sacrificed_lki.power.
        "Name:CorpseExplosionLike\nManaCost:1 B R\nTypes:Sorcery\n\
         A:SP$ DamageAll | Cost$ 1 B R ExileFromGrave<1/Creature> | NumDmg$ X | ValidCards$ Creature,Planeswalker\n\
         SVar:X:Exiled$CardPower",
        "Name:CorpseLungeLike\nManaCost:2 B\nTypes:Instant\n\
         A:SP$ DealDamage | Cost$ 2 B ExileFromGrave<1/Card.Creature/creature> | NumDmg$ X | ValidTgts$ Creature\n\
         SVar:X:Exiled$CardPower",
        // Non-combat DamageDealtOnce does NOT populate event_object in engine.
        "Name:EssenceSliverLike\nManaCost:3 W\nTypes:Creature Sliver\nPT:3/3\n\
         T:Mode$ DamageDealtOnce | ValidSource$ Sliver.inZoneBattlefield | Execute$ TrigGain | TriggerZones$ Battlefield\n\
         SVar:TrigGain:DB$ GainLife | Defined$ TriggeredSourceController | LifeAmount$ X\n\
         SVar:X:TriggerCount$DamageAmount",
        // Random damage remains refused.
        "Name:AshuzaLike\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ RepeatEach | RepeatCards$ Creature | Zone$ Battlefield | RepeatSubAbility$ D\n\
         SVar:D:DB$ DealDamage | NumDmg$ X | Defined$ Remembered\n\
         SVar:X:Count$Random.0.2",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn hallowed_respite_blink_branch_remembered_followup() {
    let script = "Name:Hallowed Respite\nManaCost:W U\nTypes:Sorcery\n\
         A:SP$ ChangeZone | ValidTgts$ Creature.nonLegendary | Origin$ Battlefield | Destination$ Exile | RememberTargets$ True | SubAbility$ DBReturn\n\
         SVar:DBReturn:DB$ ChangeZone | Defined$ Remembered | Origin$ All | Destination$ Battlefield | SubAbility$ DBBranch\n\
         SVar:DBBranch:DB$ Branch | BranchConditionSVar$ X | TrueSubAbility$ PutCounter | FalseSubAbility$ Tap\n\
         SVar:PutCounter:DB$ PutCounter | Defined$ Remembered | CounterType$ P1P1 | CounterNum$ 1 | SubAbility$ DBCleanup\n\
         SVar:Tap:DB$ Tap | Defined$ Remembered | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Remembered$Valid Creature.YouCtrl";
    let body = read(script);
    let ability = &body.abilities[0];
    assert!(
        ability.contains("Effect::Blink { target: TargetSpec::Object(&TARGET1), owner_control: true }")
            && ability.contains("Effect::IfTargetMatchesElse { filter: &Filter::YOUR_CREATURE, then: &[Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::Fixed(1) }], otherwise: &[Effect::TapTarget] }")
            && ability.contains("targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))"),
        "{ability}"
    );

    assert!(refused(&script.replace(
        "Remembered$Valid Creature.YouCtrl",
        "Remembered$Amount"
    )));
    assert!(refused(&script.replace("CounterNum$ 1", "CounterNum$ X")));
    assert!(refused(&script.replace(
        "SVar:Tap:DB$ Tap | Defined$ Remembered | SubAbility$ DBCleanup",
        "SVar:Tap:DB$ Tap | Defined$ Targeted | SubAbility$ DBCleanup"
    )));
    assert!(refused(&script.replace(
        "SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True",
        "SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True | SubAbility$ Extra\nSVar:Extra:DB$ Draw | NumCards$ 1"
    )));
}

#[test]
fn fiery_gambit_repeat_flip_coins() {
    let script = "Name:Fiery Gambit\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Creature | SubAbility$ RepeatFlip\n\
         SVar:RepeatFlip:DB$ Repeat | RepeatSubAbility$ FlipAgain | RepeatCheckSVar$ Loss | RepeatSVarCompare$ EQ0 | RepeatOptional$ True | SubAbility$ DamageCreature\n\
         SVar:FlipAgain:DB$ FlipCoin | WinSubAbility$ IncrementWins | LoseSubAbility$ IncrementLoss\n\
         SVar:IncrementWins:DB$ StoreSVar | SVar$ Win | Type$ CountSVar | Expression$ Win/Plus.1\n\
         SVar:IncrementLoss:DB$ StoreSVar | SVar$ Loss | Type$ CountSVar | Expression$ Loss/Plus.1 | SubAbility$ ResetWins\n\
         SVar:ResetWins:DB$ StoreSVar | SVar$ Win | Type$ Number | Expression$ 0\n\
         SVar:DamageCreature:DB$ DealDamage | Defined$ Targeted | NumDmg$ 3 | ConditionCheckSVar$ Win | SubAbility$ DamageOpponents\n\
         SVar:DamageOpponents:DB$ DealDamage | Defined$ Player.Opponent | NumDmg$ 6 | ConditionCheckSVar$ Win | ConditionSVarCompare$ GE2 | SubAbility$ DrawNine\n\
         SVar:DrawNine:DB$ Draw | Defined$ You | NumCards$ 9 | ConditionCheckSVar$ Win | ConditionSVarCompare$ GE3 | SubAbility$ UntapLands\n\
         SVar:UntapLands:DB$ UntapAll | ValidCards$ Land.YouCtrl | ConditionCheckSVar$ Win | ConditionSVarCompare$ GE3\n\
         SVar:Win:Number$0\n\
         SVar:Loss:Number$0";
    let body = read(script);
    assert_eq!(
        body.abilities[0],
        "spell!(&[Effect::FlipCoinsUntilLossOrStopCumulative], targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))))"
    );

    assert!(refused(&script.replace("NumDmg$ 3", "NumDmg$ 4")));
    assert!(refused(&script.replace("NumCards$ 9", "NumCards$ 7")));
    assert!(refused(
        &script.replace("RepeatOptional$ True", "RepeatOptional$ False")
    ));
}

#[test]
fn legerdemain_exchange_shared_type_second_target() {
    let script = "Name:Legerdemain\nManaCost:2 U U\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Artifact,Creature | SubAbility$ DBExchange\n\
         SVar:DBExchange:DB$ ExchangeControl | Defined$ ParentTarget | ValidTgts$ Permanent | TargetsWithSharedCardType$ ParentTarget | TargetsWithSharedTypes$ Artifact,Creature | TargetUnique$ True";
    let body = read(script);
    assert_eq!(
        body.abilities[0],
        "spell!(&[Effect::ExchangeControl], targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT_OR_CREATURE))), second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))))"
    );
    assert!(
        body.statics.contains(
            "Filter::And(&[Filter::Not(&Filter::Reference), Filter::SharesTypeWithReference(TypeSet::ARTIFACT.union(TypeSet::CREATURE))])"
        ),
        "{}",
        body.statics
    );

    assert!(refused(&script.replace(" | TargetUnique$ True", "")));
    assert!(refused(&script.replace(
        "TargetsWithSharedTypes$ Artifact,Creature",
        "TargetsWithSharedTypes$ Conspiracy"
    )));
    assert!(refused(
        &script.replace("Defined$ ParentTarget", "Defined$ Self")
    ));
}

#[test]
fn counters_on_each_creature_a_targeted_player_controls_name_that_player() {
    // `Effect::AddCounterFilter` binds `PlayerRel::Chosen` to the targeted
    // player, so the sweep must say whose creatures it means.
    let twisted = "Name:Twisted Fates\nManaCost:2 W W B\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Permanent.nonLand | SubAbility$ DBPutCounterAll\n\
         SVar:DBPutCounterAll:DB$ PutCounterAll | ValidTgts$ Player | ValidCards$ Creature | CounterType$ P1P1 | CounterNum$ 1";
    let contagion = "Name:Contagion Engine\nManaCost:6\nTypes:Artifact\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigPutCounterAll\n\
         A:AB$ Proliferate | Cost$ 4 T | Amount$ 2\n\
         SVar:TrigPutCounterAll:DB$ PutCounterAll | ValidTgts$ Player | ValidCards$ Creature | IsCurse$ True | CounterType$ M1M1 | CounterNum$ 1";
    let meadowboon = "Name:Meadowboon\nManaCost:2 W W\nTypes:Creature Elemental\nPT:3/3\nK:Evoke:3 W\n\
         T:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.Self | Execute$ TrigPutCounterAll\n\
         SVar:TrigPutCounterAll:DB$ PutCounterAll | ValidTgts$ Player | TgtPrompt$ Select a player | ValidCards$ Creature | CounterType$ P1P1 | CounterNum$ 1";
    for script in [twisted, contagion, meadowboon] {
        let body = read(script);
        assert!(
            body.statics
                .contains("Filter::ControlledBy(PlayerRel::Chosen)"),
            "{}",
            body.statics
        );
        assert!(
            body.abilities
                .iter()
                .any(|a| a.contains("Effect::AddCounterFilter")
                    && a.contains("TargetSpec::AnyPlayer")),
            "{:?}",
            body.abilities
        );
        // A second controller beside the targeted one is another sentence.
        assert!(refused(&script.replace(
            "ValidCards$ Creature |",
            "ValidCards$ Creature.YouCtrl |"
        )));
    }
}

#[test]
fn azorius_ploy_second_target_combat_prevention_effect() {
    let script = "Name:Azorius Ploy\nManaCost:1 W W U\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | ReplacementEffects$ RPrevent1 | RememberObjects$ ThisTargetedCard | ExileOnMoved$ Battlefield | SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | ValidTgts$ Creature | ReplacementEffects$ RPrevent2 | RememberObjects$ ThisTargetedCard | ExileOnMoved$ Battlefield\n\
         SVar:RPrevent1:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidSource$ Card.IsRemembered\n\
         SVar:RPrevent2:Event$ DamageDone | Prevent$ True | IsCombat$ True | ValidTarget$ Card.IsRemembered";
    let body = read(script);
    assert_eq!(
        body.abilities[0],
        "spell!(&[Effect::ModifyTargets { modifier: Modifier::PreventDamageFromIt, duration: Duration::UntilEndOfTurn }, Effect::WithSecondTarget(&[Effect::ModifyTargets { modifier: Modifier::PreventDamageToIt, duration: Duration::UntilEndOfTurn }])], targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))), second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))))"
    );

    assert!(refused(&script.replace(
        "ExileOnMoved$ Battlefield",
        "ExileOnMoved$ Battlefield | ConditionPresent$ Creature.YouCtrl"
    )));
    assert!(refused(&script.replace(
        "DBEffect:DB$ Effect | ValidTgts$ Creature | ReplacementEffects$ RPrevent2 | RememberObjects$ ThisTargetedCard",
        "DBEffect:DB$ Effect | ValidTgts$ Creature | ReplacementEffects$ RPrevent2 | RememberObjects$ Self"
    )));
}

#[test]
fn clone_second_target_accepts_up_to_one_first_target() {
    let script = "Name:UpToClone\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.YouCtrl | TargetMin$ 0 | TargetMax$ 1 | SubAbility$ DBClone\n\
         SVar:DBClone:DB$ Clone | CloneTarget$ ParentTarget | ValidTgts$ Creature.OppCtrl | TargetUnique$ True";
    let body = read(script);
    assert_eq!(
        body.abilities[0],
        "spell!(&[Effect::BecomeCopy { subject: TargetSlot::First, subject_filter: None, original: TargetSpec::ThisObject, original_is_second_target: true, until_eot: false, mods: &[] }], targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::YOUR_CREATURE))), second_targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1))))"
    );
    assert!(refused(&script.replace("TargetMax$ 1", "TargetMax$ 2")));
}

#[test]
#[allow(clippy::too_many_lines)]
fn present_zone_exile_graveyard_daytime_and_linked_exile_may_play_unlocks() {
    let exile_gate = read(
        "Name:Exile Gate God\nManaCost:1 W B\nTypes:Legendary Creature God\nPT:4/4\n\
         S:Mode$ CantAttack,CantBlock | ValidCard$ Card.Self | IsPresent$ Card | PresentZone$ Exile | PresentCompare$ LT7",
    );
    assert!(
        exile_gate.abilities.iter().any(|a| a.contains(
            "Condition::Not(&Condition::AmountAtLeast(Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::ExileAll }, 7))"
        )),
        "{:?}",
        exile_gate.abilities
    );

    let dreadlight = read(
        "Name:Dreadlight Monstrosity\nManaCost:4 U U\nTypes:Creature Crab Horror\nPT:5/5\n\
         K:Ward:2\n\
         A:AB$ Effect | Cost$ 3 U U | RememberObjects$ Self | ExileOnMoved$ Battlefield | StaticAbilities$ Unblockable | IsPresent$ Card.YouOwn | PresentZone$ Exile\n\
         SVar:Unblockable:Mode$ CantBlockBy | ValidAttacker$ Card.IsRemembered",
    );
    assert!(
        dreadlight.abilities[1]
            .contains("Amount::CountOf { filter: &Filter::OwnedByYou, zone: ZoneSel::ExileAll }"),
        "{:?} / {}",
        dreadlight.abilities,
        dreadlight.statics
    );

    let galefang = read(
        "Name:Howling Galefang\nManaCost:2 G G\nTypes:Creature Beast\nPT:4/4\n\
         K:Vigilance\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddKeyword$ Haste | IsPresent$ Card.AdventureCard+YouOwn | PresentZone$ Exile",
    );
    assert!(
        galefang.abilities[0].contains("ZoneSel::ExileAll")
            && galefang.statics.contains("Filter::HasAdventure")
            && galefang.statics.contains("Filter::OwnedByYou"),
        "{:?} / {}",
        galefang.abilities,
        galefang.statics
    );

    let all_hallows = read(
        "Name:All Hallow's Eve\nManaCost:2 B B\nTypes:Sorcery\n\
         A:SP$ ChangeZone | Origin$ Stack | Destination$ Exile | RememberChanged$ True | SubAbility$ DBPutCounter\n\
         SVar:DBPutCounter:DB$ PutCounter | Defined$ Remembered | CounterType$ SCREAM | CounterNum$ 2 | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | IsPresent$ Card.Self+counters_GE1_SCREAM | PresentZone$ Exile | Execute$ TrigRemoveCounter | TriggerZones$ Exile\n\
         SVar:TrigRemoveCounter:DB$ RemoveCounter | Defined$ Self | CounterType$ SCREAM | CounterNum$ 1 | SubAbility$ DBMoveToGraveyard\n\
         SVar:DBMoveToGraveyard:DB$ ChangeZone | Origin$ Exile | Destination$ Graveyard | Defined$ Self | SubAbility$ DBResurrection | ConditionDefined$ Self | ConditionPresent$ Card.counters_EQ0_SCREAM\n\
         SVar:DBResurrection:DB$ ChangeZoneAll | Origin$ Graveyard | Destination$ Battlefield | ChangeType$ Creature | ConditionDefined$ Self | ConditionPresent$ Card.counters_EQ0_SCREAM",
    );
    assert!(
        all_hallows.abilities[0].contains("Effect::ExileSourceWithCounters")
            && all_hallows.abilities[1].contains("zone = TriggerZone::Exile")
            && all_hallows.abilities[1].contains("Condition::SourceMatches(")
            && all_hallows.abilities[1].contains("Effect::MoveSourceToOwnerGraveyard"),
        "{:?}",
        all_hallows.abilities
    );
    assert!(
        all_hallows
            .statics
            .contains("Filter::InZone(ZoneRef::Exile)")
            && all_hallows.statics.contains("counters::SCREAM"),
        "{}",
        all_hallows.statics
    );

    let profane = read(
        "Name:Profane Procession\nManaCost:1 W B\nTypes:Legendary Enchantment\n\
         A:AB$ ChangeZone | Cost$ 3 W B | ValidTgts$ Creature | Origin$ Battlefield | Destination$ Exile | SubAbility$ DBTransform\n\
         SVar:DBTransform:DB$ SetState | ConditionZone$ Exile | ConditionPresent$ Card.ExiledWithSource | ConditionCompare$ GE3 | Defined$ Self | Mode$ Transform",
    );
    assert!(
        profane.abilities[0].contains("Effect::exile_linked(")
            && profane.abilities[0]
                .contains("Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::LinkedExile }"),
        "{:?}",
        profane.abilities
    );

    let sunstreak = read(
        "Name:Sunstreak Phoenix\nManaCost:2 R R\nTypes:Creature Phoenix\nPT:4/2\n\
         K:Flying\n\
         R:Event$ Moved | ValidCard$ Card.Self | Destination$ Battlefield | DayTime$ Neither | ReplaceWith$ DoDay | ReplacementResult$ Updated\n\
         SVar:DoDay:DB$ DayTime | Value$ Day\n\
         T:Mode$ DayTimeChanges | Execute$ TrigReturn | TriggerZones$ Graveyard\n\
         SVar:TrigReturn:AB$ ChangeZone | Cost$ 1 R | Origin$ Graveyard | Destination$ Battlefield | Tapped$ True",
    );
    assert!(
        sunstreak.enter_modifiers == ["EnterModifier::BecomeDayIfNeither"]
            && sunstreak.abilities.iter().any(|a| {
                a.contains("Trigger::DayNightChanges")
                    && a.contains("zone = TriggerZone::Graveyard")
                    && a.contains("Effect::ReturnSourceFromGraveyard")
            }),
        "{:?} / {:?}",
        sunstreak.enter_modifiers,
        sunstreak.abilities
    );

    let dawnhand = read(
        "Name:Dawnhand Dissident\nManaCost:B\nTypes:Creature Elf Warlock\nPT:1/2\n\
         A:AB$ Surveil | Cost$ T Blight<1> | Amount$ 1\n\
         A:AB$ ChangeZone | Cost$ T Blight<2> | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Card\n\
         S:Mode$ Continuous | Affected$ Creature.YouOwn+ExiledWithSource | Condition$ PlayerTurn | MayPlay$ True | EffectZone$ Battlefield | AffectedZone$ Exile | RaiseCost$ RemoveAnyCounter<3/Any/Creature>\n\
         Oracle:{T}, Blight 1: Surveil 1.\\n{T}, Blight 2: Exile target card from a graveyard.\\nDuring your turn, you may cast creature spells from among cards you own exiled with this creature by removing three counters from among creatures you control in addition to paying their other costs.",
    );
    assert!(
        dawnhand.abilities[1].contains("Effect::exile_linked(")
            && dawnhand.abilities[2].contains("zones: AltCastZones::LinkedExile")
            && dawnhand.abilities[2].contains("AltCastPrice::NormalPlus("),
        "{:?}",
        dawnhand.abilities
    );
}

#[test]
fn exile_present_and_linked_exile_soundness_refusal_guards() {
    // 2HG soundness: OppOwn in PresentZone$ Exile is a card an opponent owns,
    // never one a teammate does; two such cards may be two opponents' ones.
    let warden = "Name:Warden of the Beyond\nManaCost:2 W\nTypes:Creature Human Wizard\nPT:2/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ 2 | AddToughness$ 2 | IsPresent$ Card.OppOwn | PresentZone$ Exile";
    assert!(
        read(warden)
            .statics
            .contains("Filter::OwnedBy(PlayerRel::EachOpponent)")
    );
    assert!(refused(&format!("{warden} | PresentCompare$ GE2")));

    // Linked-exile MayPlay beside an unlinked Dig -> ExileTop producer stays refused (Rona).
    assert!(refused(
        "Name:Rona, Disciple of Gix\nManaCost:1 U B\nTypes:Legendary Creature Human Artificer\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ HistoricExile | OptionalDecider$ You\n\
         SVar:HistoricExile:DB$ ChangeZone | ValidTgts$ Card.Historic+YouOwn | Origin$ Graveyard | Destination$ Exile\n\
         S:Mode$ Continuous | MayPlay$ True | Affected$ Card.nonLand+ExiledWithSource | AffectedZone$ Exile\n\
         A:AB$ Dig | Cost$ 4 T | Defined$ You | DigNum$ 1 | ChangeNum$ All | DestinationZone$ Exile"
    ));

    // Redemptor ExiledWithSource$CardPower, Intrepid CastSa Spell.MayPlaySource,
    // and Deathmist FaceDown GY return stay refused.
    for script in [
        "Name:Redemptor Dreadnought\nManaCost:5\nTypes:Artifact Creature\nPT:4/4\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigPump | IsPresent$ Card.ExiledWithSource | PresentZone$ Exile\n\
         SVar:TrigPump:DB$ Pump | Defined$ Self | NumDef$ +Y | NumAtt$ +Y\n\
         SVar:Y:Count$ValidExile Card.ExiledWithSource$CardPower",
        "Name:Intrepid Paleontologist\nManaCost:1 G\nTypes:Creature Human Druid\nPT:2/2\n\
         A:AB$ ChangeZone | Cost$ 2 | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Card\n\
         S:Mode$ Continuous | MayPlay$ True | Affected$ Dinosaur.ExiledWithSource+YouOwn | AffectedZone$ Exile\n\
         T:Mode$ SpellCast | ValidCard$ Card.CastSa Spell.MayPlaySource | Execute$ TrigEffect | Static$ True | TriggerZones$ Battlefield\n\
         SVar:TrigEffect:DB$ Draw | Defined$ You | NumCards$ 1",
        "Name:Deathmist Raptor\nManaCost:1 G G\nTypes:Creature Dinosaur Beast\nPT:3/3\n\
         T:Mode$ TurnFaceUp | ValidCard$ Permanent.YouCtrl | Execute$ TrigChange | TriggerZones$ Graveyard | OptionalDecider$ You\n\
         SVar:TrigChange:DB$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | FaceDown$ True",
    ] {
        assert!(refused(script), "must refuse: {script}");
    }
}

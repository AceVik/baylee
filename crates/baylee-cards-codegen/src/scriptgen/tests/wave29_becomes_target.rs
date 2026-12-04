use super::{read, refused};
use baylee_cards_dsl::Filter;
use baylee_core::generated::subtypes;

#[test]
fn wave29_valiant_and_first_time_becomes_target() {
    let valiant = read(
        "Name:Valiant Mouse Fixture\nManaCost:R\nTypes:Creature Mouse\nPT:1/1\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | ValidSource$ SpellAbility.YouCtrl | TriggerZones$ Battlefield | Valiant$ True | Execute$ TrigCounter\n\
         SVar:TrigCounter:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert_eq!(valiant.abilities.len(), 1);
    assert!(
        valiant.abilities[0].contains("Trigger::BecomesTargetEx")
            && valiant.abilities[0].contains("target: Some(&Filter::This)")
            && valiant.abilities[0].contains("source: TargetSourceKind::SpellOrAbility")
            && valiant.abilities[0].contains("source_controller: Some(PlayerRel::You)")
            && valiant.abilities[0].contains("first_time_each_turn: true"),
        "{:?}",
        valiant.abilities
    );

    let first_time_counter = read(
        "Name:Glasskite Fixture\nManaCost:4 U U\nTypes:Creature Spirit\nPT:4/4\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | TriggerZones$ Battlefield | FirstTime$ True | Execute$ TrigCounter\n\
         SVar:TrigCounter:DB$ Counter | Defined$ TriggeredSourceSA",
    );
    assert_eq!(first_time_counter.abilities.len(), 1);
    assert!(
        first_time_counter.abilities[0].contains("Trigger::BecomesTargetEx")
            && first_time_counter.abilities[0].contains("source: TargetSourceKind::SpellOrAbility")
            && first_time_counter.abilities[0].contains("source_controller: None")
            && first_time_counter.abilities[0].contains("first_time_each_turn: true")
            && first_time_counter.abilities[0].contains("CounterEventSpellOrAbility"),
        "{:?}",
        first_time_counter.abilities
    );
}

#[test]
fn wave29_source_kinds_and_player_and_other_permanent_targets() {
    let spell_only = read(
        "Name:Spell Only Drain Fixture\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | ValidSource$ Spell | TriggerZones$ Battlefield | Execute$ TrigLose\n\
         SVar:TrigLose:DB$ LoseLife | Defined$ TriggeredSourceSAController | LifeAmount$ 5",
    );
    assert!(
        spell_only.abilities[0].contains("source: TargetSourceKind::Spell")
            && spell_only.abilities[0].contains("source_controller: None")
            && spell_only.abilities[0].contains("first_time_each_turn: false")
            && spell_only.abilities[0].contains("PlayerRel::EventPlayer"),
        "{:?}",
        spell_only.abilities
    );

    let instant_sorcery_pump = read(
        "Name:Instant Sorcery Pump Fixture\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ BecomesTarget | ValidTarget$ Creature.YouCtrl+inZoneBattlefield | ValidSource$ Instant,Sorcery | TriggerZones$ Battlefield | Execute$ TrigPump\n\
         SVar:TrigPump:DB$ Pump | Defined$ TriggeredTarget | NumAtt$ +3 | NumDef$ +3",
    );
    assert!(
        instant_sorcery_pump.abilities[0]
            .contains("TargetSourceKind::SpellMatching(&Filter::INSTANT_OR_SORCERY)")
            && instant_sorcery_pump.abilities[0].contains("Effect::PumpEventObject"),
        "{:?}",
        instant_sorcery_pump.abilities
    );

    let opp_bounce_target = read(
        "Name:Cloud Bounce Fixture\nManaCost:2 W U\nTypes:Enchantment\n\
         T:Mode$ BecomesTarget | ValidTarget$ Permanent.YouCtrl+Other+inZoneBattlefield | ValidSource$ SpellAbility.OppCtrl | TriggerZones$ Battlefield | OptionalDecider$ You | Execute$ TrigBounce\n\
         SVar:TrigBounce:DB$ ChangeZone | Origin$ Battlefield | Destination$ Hand | Defined$ TriggeredTargetLKICopy",
    );
    assert!(
        opp_bounce_target.abilities[0].contains("Trigger::BecomesTargetEx")
            && opp_bounce_target.abilities[0]
                .contains("source_controller: Some(PlayerRel::Opponent)")
            && opp_bounce_target.abilities[0].contains("Effect::bounce(TargetSpec::EventObject)"),
        "{:?}",
        opp_bounce_target.abilities
    );

    let you_targeted = read(
        "Name:Amulet Fixture\nManaCost:2\nTypes:Artifact\n\
         T:Mode$ BecomesTarget | ValidSource$ SpellAbility.OppCtrl | ValidTarget$ You | TriggerZones$ Battlefield | Execute$ TrigCounter\n\
         SVar:TrigCounter:DB$ Counter | Defined$ TriggeredSourceSA | UnlessCost$ 1 | UnlessPayer$ TriggeredSourceSAController",
    );
    assert!(
        you_targeted.abilities[0].contains("Trigger::BecomesTargetEx")
            && you_targeted.abilities[0].contains("target: None")
            && you_targeted.abilities[0].contains("you: true")
            && you_targeted.abilities[0].contains("source_controller: Some(PlayerRel::Opponent)"),
        "{:?}",
        you_targeted.abilities
    );

    let aura_only = read(
        "Name:Aura Target Fixture\nManaCost:1 W U\nTypes:Creature Spirit\nPT:1/1\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | ValidSource$ Spell.Aura | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        aura_only.abilities[0].contains("TargetSourceKind::SpellMatching(&Filter::AURA)"),
        "{:?}",
        aura_only.abilities
    );
    assert_eq!(
        Filter::AURA,
        Filter::HasSubtype(subtypes::enchantment::AURA)
    );

    let ability_you = read(
        "Name:Ability You Fixture\nManaCost:1 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | ValidSource$ Ability.YouCtrl | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        ability_you.abilities[0].contains("source: TargetSourceKind::Ability")
            && ability_you.abilities[0].contains("source_controller: Some(PlayerRel::You)"),
        "{:?}",
        ability_you.abilities
    );
}

#[test]
fn wave29_becomes_target_preserves_legacy_and_refuses_unsupported() {
    let legacy_self = read(
        "Name:Legacy Illusion Fixture\nManaCost:1 U\nTypes:Creature Illusion\nPT:2/2\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | TriggerZones$ Battlefield | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | SacValid$ Self",
    );
    assert!(
        legacy_self.abilities[0].contains("Trigger::BecomesTarget,"),
        "{:?}",
        legacy_self.abilities
    );

    let legacy_opp = read(
        "Name:Legacy Opp Fixture\nManaCost:2 W\nTypes:Enchantment\n\
         T:Mode$ BecomesTarget | ValidTarget$ Creature.YouCtrl+inZoneBattlefield | ValidSource$ SpellAbility.OppCtrl | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        legacy_opp.abilities[0].contains("Trigger::TargetedByOpponent"),
        "{:?}",
        legacy_opp.abilities
    );

    for bad in [
        "Name:BadFirstTimePlayer\nManaCost:2\nTypes:Artifact\n\
         T:Mode$ BecomesTarget | ValidTarget$ You | FirstTime$ True | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadValidSourceBackup\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | ValidSource$ Ability.Backup | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
        "Name:BadValiantFalse\nManaCost:R\nTypes:Creature\nPT:1/1\n\
         T:Mode$ BecomesTarget | ValidTarget$ Card.Self | Valiant$ False | TriggerZones$ Battlefield | Execute$ D\nSVar:D:DB$ Draw | NumCards$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

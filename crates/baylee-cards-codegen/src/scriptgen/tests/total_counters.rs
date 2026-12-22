use super::{read, refused};

#[test]
fn mana_counts_the_source_after_prior_effects_and_preserves_restrictions() {
    let card = read(
        "Name:Relay Battery\nManaCost:4\nTypes:Artifact\n\
         T:Mode$ Phase | ValidPlayer$ You | Phase$ Main1 | Execute$ Store\n\
         SVar:Store:DB$ PutCounter | CounterNum$ 3 | CounterType$ CHARGE | Defined$ Self | SubAbility$ Output\n\
         SVar:Output:DB$ Mana | Amount$ Units | Produced$ R\n\
         A:AB$ Mana | Produced$ U | Amount$ Units | Cost$ T | RestrictValid$ Spell.nonCreature\n\
         SVar:Units:Count$CardCounters.ALL",
    );
    let trigger = card
        .abilities
        .iter()
        .find(|line| line.contains("FirstMain"))
        .unwrap();
    let (before, _) = trigger
        .split_once("Effect::mana_dynamic(ManaColor::Red, Amount::TotalCountersOnSource)")
        .unwrap();
    assert!(before.contains("CounterKind::Charge"));
    assert!(
        card.abilities
            .iter()
            .any(|line| line.contains("Amount::TotalCountersOnSource).restricted"))
    );
    assert!(refused(
        "Name:False Battery\nManaCost:3\nTypes:Artifact\n\
         A:AB$ Mana | Produced$ R | Amount$ Units | Cost$ T\n\
         SVar:Units:Count$CardCounters.ALL/Unknown.3"
    ));
}

#[test]
fn total_counters_reader_preserves_kind_union_and_controller() {
    let read_count = |count| {
        read(&format!(
            "Name:Counter Census\nManaCost:1 G\nTypes:Instant\n\
             A:SP$ GainLife | LifeAmount$ N\nSVar:N:{count}"
        ))
    };
    let mixed = read_count("Count$Valid Creature.YouCtrl,Artifact.YouCtrl$CardCounters.ALL");
    assert!(mixed.abilities[0].contains("controller: Some(PlayerRel::You), kind: None"));
    assert!(
        mixed
            .statics
            .lines()
            .any(|line| line.contains("ARTIFACT_OR_CREATURE")
                || (line.contains("Filter::Or")
                    && line.contains("CREATURE")
                    && line.contains("ARTIFACT")))
    );

    let named = read_count("Count$Valid Creature.YouCtrl+Other$CardCounters.TIME");
    assert!(named.abilities[0].contains("kind: Some(CounterKind::Time), exclude_source: true"));
}

#[test]
fn total_counters_reader_needs_a_single_player_target_for_targeted_player() {
    let spell = |target| {
        format!(
            "Name:Foreign Counter Census\nManaCost:1 G\nTypes:Instant\n\
             A:SP$ GainLife | LifeAmount$ N{target}\n\
             SVar:N:Count$Valid Creature.ControlledBy TargetedPlayer$CardCounters.ALL"
        )
    };
    let card = read(&spell(" | ValidTgts$ Player"));
    assert!(card.abilities[0].contains("controller: Some(PlayerRel::Chosen), kind: None"));
    assert!(refused(&spell("")));
}

#[test]
fn total_counters_characteristic_reader_requires_a_layer_safe_filter() {
    let characteristic = |operand| {
        format!(
            "Name:Counting Wanderer\nManaCost:1 G\nTypes:Creature Wizard\nPT:*/3\n\
             S:Mode$ Continuous | CharacteristicDefining$ True | SetPower$ S\nSVar:S:{operand}"
        )
    };
    let card = read(&characteristic(
        "Count$Valid Land.YouCtrl$CardCounters.P1P1",
    ));
    assert!(card.abilities[0].contains("Modifier::CharacteristicPTSeparate"));
    assert!(card.abilities[0].contains("PtCount::TotalCountersAmong"));
    assert!(card.abilities[0].contains("kind: Some(CounterKind::P1P1)"));
    for unsupported in [
        "Count$Valid Creature.powerGE2$CardCounters.P1P1",
        "Count$Valid Creature.ControlledBy TargetedPlayer$CardCounters.P1P1",
        "Count$Valid Land.YouCtrl$CardCounters.UNKNOWN_KIND",
    ] {
        assert!(refused(&characteristic(unsupported)), "{unsupported}");
    }
}

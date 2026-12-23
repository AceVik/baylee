use super::{cats, parse, read, refusal_reason, refused};

#[test]
fn fixed_division_refuses_exact_x_when_the_cast_cannot_bound_x() {
    // A spell's X is bounded as it is cast; an ability's is not.
    let text = "Name:Ember Array\nManaCost:2 R R\nTypes:Artifact\n\
                A:AB$ DealDamage | Cost$ X T | ValidTgts$ Creature,Planeswalker | NumDmg$ 6 \
                | TargetMin$ Count | TargetMax$ Count | DividedAsYouChoose$ 6\n\
                SVar:Count:Count$xPaid";
    assert!(refused(text));
    assert_eq!(
        refusal_reason(&parse(text), &cats(), None).as_deref(),
        Some("divided damage with `TargetMin$ Count`")
    );
}

#[test]
fn player_damage_without_a_source_filter_triggers_for_each_source() {
    for (target, combat, trigger) in [
        (
            "Player",
            " | CombatDamage$ True",
            "Trigger::DealsCombatDamageToPlayer(&Filter::Any)",
        ),
        (
            "You",
            " | CombatDamage$ True",
            "Trigger::DealsCombatDamageToYou(&Filter::Any)",
        ),
        (
            "Player.Opponent",
            " | CombatDamage$ True",
            "Trigger::DealsCombatDamageToOpponent(&Filter::Any)",
        ),
        (
            "Player",
            "",
            "Trigger::DealsDamageToPlayer { source: &Filter::Any, player: PlayerRel::EachPlayer }",
        ),
        (
            "Player.You",
            "",
            "Trigger::DealsDamageToPlayer { source: &Filter::Any, player: PlayerRel::You }",
        ),
        (
            "Opponent",
            "",
            "Trigger::DealsDamageToOpponent(&Filter::Any)",
        ),
    ] {
        let body = read(&format!(
            "Name:Test Damage Watch\nManaCost:2 R\nTypes:Enchantment\n\
             T:Mode$ DamageDone | ValidTarget$ {target}{combat} | Execute$ Result\n\
             SVar:Result:DB$ Draw | NumCards$ 1"
        ));
        let actual = &body.abilities[0];
        assert!(
            actual.starts_with(&format!("triggered!({trigger},")),
            "{actual}"
        );
    }
}

#[test]
fn another_player_includes_teammates_and_damage_can_supply_the_amount() {
    let body = read(
        "Name:Test Wound Watch\nManaCost:2 B\nTypes:Enchantment\n\
         T:Mode$ DamageDone | ValidSource$ Card.YouCtrl | ValidTarget$ Player.Other | Execute$ Result\n\
         SVar:Result:DB$ PutCounter | Defined$ Self | CounterType$ CHARGE | CounterNum$ Packet\n\
         SVar:Packet:TriggerCount$DamageAmount",
    );
    let trigger = &body.abilities[0];
    assert!(trigger.starts_with(
        "triggered!(Trigger::DealsDamageToPlayer { source: &Filter::ControlledByYou, player: PlayerRel::EachOtherPlayer },"
    ));
    assert!(trigger.contains("Amount::EventAmount"));
}

#[test]
fn player_damage_triggers_refuse_unrepresented_event_restrictions() {
    for clause in [
        "ValidTarget$ Player,Battle",
        "ValidTarget$ Player.Other | CombatDamage$ True",
        "ValidTarget$ Opponent | DamageAmount$ GE3",
        "ValidTarget$ You | CombatDamage$ False | DamageAmount$ GE3",
    ] {
        let bad = format!(
            "Name:Test Damage Watch\nManaCost:2 R\nTypes:Enchantment\n\
             T:Mode$ DamageDone | {clause} | Execute$ Result\n\
             SVar:Result:DB$ Draw | NumCards$ 1"
        );
        assert!(refused(&bad), "{bad}");
    }
}

use super::*;

#[test]
fn trigger_limits_require_the_right_event_or_resolution_history() {
    let life_gain = "Name:Patient Observer\nTypes:Enchantment\n\
        T:Mode$ LifeGained | TriggerZones$ Battlefield | ValidPlayer$ You | Execute$ Record\n\
        SVar:Record:DB$ Draw | NumCards$ 1";
    let limited_trigger = life_gain.replace(" | Execute$", " | ActivationLimit$ 1 | Execute$");
    let ability = &read(&limited_trigger).abilities[0];
    assert!(ability.contains("Trigger::GainsLife(PlayerRel::You)"));
    assert!(ability.contains("once_per_turn = true"));

    for (fields, refusal) in [
        ("FirstTime$ True", "LifeGained.FirstTime"),
        (
            "OptionalDecider$ You | ResolvedLimit$ 1",
            "LifeGained.ResolvedLimit",
        ),
    ] {
        let script = life_gain.replace(" | Execute$", &format!(" | {fields} | Execute$"));
        let reason = refusal_reason(&parse(&script), &cats(), None);
        assert!(reason.is_some_and(|reason| reason.contains(refusal)));
    }
}

#[test]
fn spell_cast_single_target_keeps_caster_and_spell_types() {
    let body = read(
        "Name:Focused Study\nTypes:Enchantment\n\
         T:Mode$ SpellCast | Execute$ Study | ValidSA$ Spell.singleTarget | TriggerZones$ Battlefield | ValidActivatingPlayer$ Opponent\n\
         T:Mode$ SpellCast | Execute$ Other | ValidSA$ Instant.singleTarget,Sorcery.singleTarget | TriggerZones$ Battlefield | ValidActivatingPlayer$ You\n\
         SVar:Study:DB$ Draw | NumCards$ 1\n\
         SVar:Other:DB$ Draw | NumCards$ 2",
    );
    assert!(body.abilities[0].starts_with("triggered!(Trigger::SpellCast(&TRIGGER1),"));
    assert!(body.abilities[1].starts_with("triggered!(Trigger::SpellCast(&TRIGGER2),"));
    assert!(body.statics.contains(
        "static TRIGGER1: Filter = Filter::And(&[Filter::WithSingleTarget, Filter::ControlledByOpponent]);"
    ));
    assert!(body.statics.contains(
        "static TRIGGER2: Filter = Filter::And(&[Filter::Or(&[Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::WithSingleTarget]), Filter::And(&[Filter::HasType(TypeSet::SORCERY), Filter::WithSingleTarget])]), Filter::ControlledByYou]);"
    ));
}

#[test]
fn a_first_attack_each_turn_is_read_as_it_triggers_and_never_again() {
    let first = read(
        "Name:Eager Duelist\nTypes:Creature Human Warrior\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | FirstAttack$ True | Execute$ Rally\n\
         SVar:Rally:DB$ GainLife | LifeAmount$ 1",
    );
    let ability = &first.abilities[0];
    assert!(
        ability.contains("Trigger::Attacks(&Filter::This)"),
        "{ability}"
    );
    assert!(
        ability.contains(
            "condition = Some(Condition::TriggerOnly(&Condition::SourceAttackingForTheFirstTimeThisTurn))"
        ),
        "{ability}"
    );
    // Another creature's first attack is not this source's: refused.
    let other = "Name:Watching Duelist\nTypes:Creature Human Warrior\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Creature.YouCtrl | TriggerZones$ Battlefield | FirstAttack$ True | Execute$ Rally\n\
         SVar:Rally:DB$ GainLife | LifeAmount$ 1";
    let reason = refusal_reason(&parse(other), &cats(), None);
    assert!(reason.is_some_and(|reason| reason.contains("FirstAttack")));
}

#[test]
fn the_first_combat_phase_is_an_intervening_if() {
    let body = read(
        "Name:Opening Gambit\nTypes:Creature Human Soldier\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | FirstCombat$ True | Execute$ Rally\n\
         SVar:Rally:DB$ GainLife | LifeAmount$ 1",
    );
    let ability = &body.abilities[0];
    assert!(
        ability.contains("condition = Some(Condition::FirstCombatPhaseOfTurn)"),
        "{ability}"
    );
}

#[test]
fn one_or_more_targets_of_an_activated_ability_need_the_once_each_turn_limit() {
    let watch = "Name:Wary Steward\nTypes:Creature Human\nPT:2/2\n\
         T:Mode$ BecomesTargetOnce | ValidTarget$ Creature.YouCtrl | ValidSource$ Activated | TriggerZones$ Battlefield | ActivationLimit$ 1 | Execute$ Note\n\
         SVar:Note:DB$ Draw | NumCards$ 1";
    let ability = &read(watch).abilities[0];
    assert!(
        ability.contains(
            "source: TargetSourceKind::AbilityMatching(&Filter::ActivatedAbilityFrom(&Filter::Any))"
        ),
        "{ability}"
    );
    assert!(ability.contains("once_per_turn = true"), "{ability}");
    // Without the limit "one or more" is one trigger per targeting, which
    // the per-target trigger cannot say.
    let unlimited = watch.replace(" | ActivationLimit$ 1", "");
    assert!(refused(&unlimited));
}

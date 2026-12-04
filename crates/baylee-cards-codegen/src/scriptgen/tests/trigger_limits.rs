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

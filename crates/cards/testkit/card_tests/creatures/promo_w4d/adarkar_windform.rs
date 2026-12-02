#[allow(clippy::wildcard_imports)]
use super::*;

fn adarkar_windform() -> CardIndex {
    card_index("dd66b8ab-14a9-455b-98f6-5356df72a522")
}

fn snow_covered_island() -> CardIndex {
    card_index("5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0")
}

#[test]
fn adarkar_windform_requires_snow_mana_to_strip_flying() {
    let p0 = PlayerId::new(0);
    let mut no_snow = Duel::new(SEED, island())
        .battlefield(0, &[adarkar_windform(), island(), plains()])
        .start();
    keep_mulligans(&mut no_snow);
    reach_main_phase(&mut no_snow, p0);

    let form = on_battlefield(&no_snow, p0, adarkar_windform()).expect("Windform out");
    tap_all_mana(&mut no_snow, p0);
    let Pending::Priority { legal, .. } = no_snow.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(id, idx)| *id == form && *idx == 0),
        "non-snow mana must not satisfy {{1}}{{S}}"
    );
}

#[test]
fn adarkar_windform_removes_flying_from_target_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[adarkar_windform(), snow_covered_island(), plains()])
        .battlefield(1, &[wind_drake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let form = on_battlefield(&engine, p0, adarkar_windform()).expect("Windform out");
    let drake = on_battlefield(&engine, p1, wind_drake()).expect("Wind Drake out");
    assert!(keywords(&engine, drake).contains(KeywordSet::FLYING));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, adarkar_windform(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![drake],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(!keywords(&engine, drake).contains(KeywordSet::FLYING));
    let blockers = attack_and_collect_blocks(&mut engine, form, p1);
    assert!(!blockers.iter().any(|b| b.blocker == drake));
}

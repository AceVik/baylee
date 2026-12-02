//! Tests for `Crumbling Ashes` (`2e4030eb-c74f-4f81-8d35-8f1d080b15cf`).
use super::*;

fn crumbling_ashes() -> CardIndex {
    card_index("2e4030eb-c74f-4f81-8d35-8f1d080b15cf")
}

fn biting_tether() -> CardIndex {
    card_index("1ea20ecb-1919-4be7-b0bb-d79d2dec98fd")
}

#[test]
fn crumbling_ashes_destroys_only_creatures_with_minus_one_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(515, swamp())
        .battlefield(
            0,
            &[
                crumbling_ashes(),
                grizzly_bears(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[moss_kami()])
        .hand(0, &[biting_tether()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let kami = on_battlefield(&engine, p1, moss_kami()).unwrap();
    w5_cast_aura(&mut engine, p0, biting_tether(), kami);

    // Turn 3 upkeep: Biting Tether places the first -1/-1 counter (5/5 -> 4/4).
    w5_advance_to_turn_main(&mut engine, 3, p0);
    assert_eq!(counters_on(&engine, kami, CounterKind::M1M1), 1);

    // Turn 5 upkeep: Crumbling Ashes sees the -1/-1 counter and excludes Grizzly Bears.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let menu = target_menu(&engine);
    assert!(menu.contains(&kami));
    assert!(!menu.contains(&bears));
    aim_at(&mut engine, p0, kami);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, moss_kami()).is_none());
    assert!(in_graveyard(&engine, p1, moss_kami()).is_some());
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
}

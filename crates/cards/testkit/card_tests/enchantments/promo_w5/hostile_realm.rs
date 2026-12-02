//! Tests for `Hostile Realm` (`e7c3bd74-959c-4b07-b13d-30fe0f0ede2a`).
use super::*;

fn hostile_realm() -> CardIndex {
    card_index("e7c3bd74-959c-4b07-b13d-30fe0f0ede2a")
}

#[test]
fn hostile_realm_enchants_land_and_grants_falter_tap_ability() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(529, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                forest(),
                coral_commando(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[hostile_realm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let host_land = on_battlefield(&engine, p0, forest()).unwrap();
    let commando = on_battlefield(&engine, p0, coral_commando()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    tap_all_mana_but(&mut engine, p0, Some(forest()));
    cast_with_floating(&mut engine, p0, hostile_realm());
    let menu = target_menu(&engine);
    assert!(menu.contains(&host_land));
    assert!(!menu.contains(&commando));
    aim_at(&mut engine, p0, host_land);
    pass_until(&mut engine, stack_is_empty);

    w5_activate_granted(&mut engine, p0, host_land);
    aim_at(&mut engine, p0, opp_bears);
    pass_until(&mut engine, stack_is_empty);

    let blockers = attack_and_collect_blocks(&mut engine, commando, p1);
    assert!(blockers.is_empty());
}

//! Tests for `Canopy Cover` (`5b84101e-7e23-437d-835c-409bc061ecbb`).
use super::*;

fn canopy_cover() -> CardIndex {
    card_index("5b84101e-7e23-437d-835c-409bc061ecbb")
}

#[test]
fn canopy_cover_restricts_blockers_and_opponents_targeting() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(605, forest())
        .battlefield(0, &[forest(), forest(), forest(), grizzly_bears()])
        .battlefield(1, &[coral_commando(), rib_cage_spider(), mountain()])
        .hand(0, &[canopy_cover(), giant_growth()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();
    let spider = on_battlefield(&engine, p1, rib_cage_spider()).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, canopy_cover());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    // Controller can still target enchanted creature with Giant Growth.
    cast_with_floating(&mut engine, p0, giant_growth());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (5, 5));

    // Only Reach/Flying creatures can block it.
    let blockers = attack_and_collect_blocks(&mut engine, bears, p1);
    assert!(!blockers.iter().any(|b| b.blocker == commando));
    assert!(blockers.iter().any(|b| b.blocker == spider));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // Opponent's Shock cannot target enchanted Bears.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, shock());
    let menu = target_menu(&engine);
    assert!(!menu.contains(&bears));
}

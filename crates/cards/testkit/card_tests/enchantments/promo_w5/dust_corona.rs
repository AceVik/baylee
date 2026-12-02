//! Tests for `Dust Corona` (`3f9ab49b-81fc-487e-8613-e30afcae164d`).
use super::*;

fn dust_corona() -> CardIndex {
    card_index("3f9ab49b-81fc-487e-8613-e30afcae164d")
}

#[test]
fn dust_corona_pumps_power_and_blocks_flyers_from_blocking() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(521, mountain())
        .battlefield(0, &[mountain(), grizzly_bears()])
        .battlefield(1, &[serra_angel(), llanowar_elves()])
        .hand(0, &[dust_corona()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    w5_cast_aura(&mut engine, p0, dust_corona(), bears);

    assert_eq!(pt(&engine, bears), (4, 2));
    let blockers = attack_and_collect_blocks(&mut engine, bears, p1);
    assert!(!blockers.iter().any(|b| b.blocker == angel));
    assert!(blockers.iter().any(|b| b.blocker == elves));
}

//! Nagao, Bound by Honor — {3}{W} — Legendary Creature — Human Samurai (3/3)
//! "Bushido 1; Whenever Nagao, Bound by Honor attacks, Samurai creatures you control
//!  get +1/+1 until end of turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nagao_bound_by_honor() -> CardIndex {
    card_index("6207ec81-342a-49e4-ae07-426397eef0ec")
}

fn nezumi_ronin() -> CardIndex {
    card_index("0f9672ac-f4fc-46e8-9fe5-93b3e66810a4")
}

fn samurai_enforcers() -> CardIndex {
    card_index("9d0d19e4-34f9-4bfa-9c8b-74356d223a18")
}

#[test]
fn nagao_pumps_your_samurai_on_attack_and_gains_bushido_1_when_blocked() {
    let mut e = lk::game(
        18,
        &[nagao_bound_by_honor(), nezumi_ronin(), grizzly_bears()],
        &[samurai_enforcers(), scathe_zombies()],
        &[],
        &[],
    );
    let nagao = lk::obj(&e, lk::P0, nagao_bound_by_honor());
    let ronin = lk::obj(&e, lk::P0, nezumi_ronin());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_samurai = lk::obj(&e, lk::P1, samurai_enforcers());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    let _ = lk::attack(&mut e, &[nagao]);
    assert_eq!(pt(&e, nagao), (4, 4));
    assert_eq!(pt(&e, ronin), (4, 2));
    assert_eq!(pt(&e, bears), (2, 2));
    assert_eq!(pt(&e, opp_samurai), (4, 4));

    lk::block(&mut e, &[(zombies, nagao)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, nagao), (5, 5));

    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, scathe_zombies()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, nagao), (3, 3));
    assert_eq!(pt(&e, ronin), (3, 1));
}

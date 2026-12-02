//! `crates/cards/sets/2019/src/pwar/narset_parter_of_veils.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn narset_parter_of_veils() -> CardIndex {
    card_index("ab26fbe2-e808-48b9-8d0d-3fbb6c3d554f")
}

#[test]
fn narset_parter_of_veils_caps_opponent_draws_and_digs_noncreature() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[narset_parter_of_veils()])
            .hand(0, &[lightning_bolt()])
            .hand(1, &[counsel_of_the_soratami()]),
    );
    let narset = on_battlefield(&e, p0, narset_parter_of_veils()).expect("Narset");
    let top_bolt = hand_to_library_top(&mut e, p0, lightning_bolt());

    activate(&mut e, p0, narset_parter_of_veils(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![top_bolt]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, narset, CounterKind::Loyalty), 3);
    assert_eq!(e.state().object(top_bolt).expect("Bolt").zone, Zone::Hand);

    reach_their_main_phase(&mut e, p1);
    float_all_mana(&mut e, p1, 4);
    let opp_hand_before = e.state().zones.list(ZoneLocation::Hand(p1)).len();
    cast_with_floating(&mut e, p1, counsel_of_the_soratami());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_hand_before - 1
    );
}

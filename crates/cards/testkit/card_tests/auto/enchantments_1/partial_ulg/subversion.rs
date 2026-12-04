use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn subversion_gains_only_the_life_opponents_actually_lose_to_its_trigger() {
    let subversion = card_index("0772c5d2-9189-47e2-b0ee-13babd94ea93");
    let (controller, protected, unprotected) = (kit::P0, kit::P1, kit::P2);
    let mut engine = Duel::table(SEED, swamp(), 3)
        .battlefield(
            0,
            &[swamp(), swamp(), swamp(), swamp(), swamp(), mountain()],
        )
        .battlefield(1, &[index::PLATINUM_EMPERION])
        .hand(0, &[subversion, lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, controller);

    tap_all_mana_but(&mut engine, controller, Some(mountain()));
    cast_with_floating(&mut engine, controller, subversion);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    cast_from_hand(&mut engine, controller, lightning_bolt());
    lk::aim(&mut engine, &[], &[unprotected]);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::life(&engine, controller), 20);
    assert_eq!(lk::life(&engine, protected), 20);
    assert_eq!(lk::life(&engine, unprotected), 17);

    kit::walk_to_next_own_main(&mut engine, controller);

    assert_eq!(lk::life(&engine, controller), 21);
    assert_eq!(lk::life(&engine, protected), 20);
    assert_eq!(lk::life(&engine, unprotected), 16);
}

//! Tests for `Sigil of the Nayan Gods` (`92017087-18f4-46ee-8808-5959d31d0011`).
use super::*;

fn sigil_of_the_nayan_gods() -> CardIndex {
    card_index("92017087-18f4-46ee-8808-5959d31d0011")
}

#[test]
fn sigil_of_the_nayan_gods_scales_with_creatures_you_control() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(547, plains())
        .battlefield(
            0,
            &[forest(), forest(), plains(), plains(), grizzly_bears()],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[sigil_of_the_nayan_gods(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, sigil_of_the_nayan_gods());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (3, 3));

    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (4, 4));
}

#[test]
fn sigil_of_the_nayan_gods_cycles_from_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(548, forest())
        .battlefield(0, &[forest()])
        .hand(0, &[sigil_of_the_nayan_gods()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let before = hand_count(&engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sigil_of_the_nayan_gods(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, sigil_of_the_nayan_gods()).is_some());
    assert_eq!(hand_count(&engine, p0), before);
}

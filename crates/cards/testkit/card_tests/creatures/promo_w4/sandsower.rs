//! `cards/creatures/promo_w4/sandsower.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sandsower() -> CardIndex {
    card_index("1dce1f39-eacb-4d29-899b-55569284c7ed")
}

/// Sandsower ({3}{W} 1/3 Spirit):
/// "Tap three untapped creatures you control: Tap target creature."
#[test]
fn sandsower_taps_three_untapped_creatures_to_tap_target_creature() {
    // Only two untapped creatures: cannot activate.
    let mut e_two = lk::game(
        SEED,
        &[sandsower(), llanowar_elves()],
        &[craw_wurm()],
        &[],
        &[],
    );
    assert!(!lk::offered(&e_two, sandsower(), lk::P0, 0));

    // Three untapped creatures: taps all three and taps target creature.
    let mut e = lk::game(
        SEED,
        &[sandsower(), llanowar_elves(), grizzly_bears()],
        &[craw_wurm()],
        &[],
        &[],
    );
    let sower = lk::obj(&e, lk::P0, sandsower());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_wurm = lk::obj(&e, lk::P1, craw_wurm());
    assert_eq!(pt(&e, sower), (1, 3));
    assert!(!lk::tapped(&e, opp_wurm));

    activate(&mut e, lk::P0, sandsower(), 0);
    lk::aim(&mut e, &[opp_wurm], &[]);
    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected TapN prompt, got {:?}", e.pending());
    };
    assert_eq!((min, max), (3, 3));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![sower, elf, bear],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, sower));
    assert!(lk::tapped(&e, elf));
    assert!(lk::tapped(&e, bear));
    assert!(lk::tapped(&e, opp_wurm));
}

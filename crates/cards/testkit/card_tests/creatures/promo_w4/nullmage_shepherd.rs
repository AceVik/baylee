//! `cards/creatures/promo_w4/nullmage_shepherd.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nullmage_shepherd() -> CardIndex {
    card_index("4dcfd397-9d29-420c-8fd8-c7c2a99de122")
}

/// Nullmage Shepherd ({3}{G} 2/4 Elf Shaman):
/// "Tap four untapped creatures you control: Destroy target artifact or
/// enchantment."
#[test]
fn nullmage_shepherd_taps_four_creatures_to_destroy_artifact_or_enchantment() {
    // Only three untapped creatures: cannot activate.
    let mut e_three = lk::game(
        SEED,
        &[nullmage_shepherd(), llanowar_elves(), grizzly_bears()],
        &[sol_ring()],
        &[],
        &[],
    );
    assert!(!lk::offered(&e_three, nullmage_shepherd(), lk::P0, 0));

    // Four untapped creatures: taps all four and destroys target artifact.
    let mut e = lk::game(
        SEED,
        &[
            nullmage_shepherd(),
            llanowar_elves(),
            grizzly_bears(),
            ornithopter(),
        ],
        &[sol_ring()],
        &[],
        &[],
    );
    let shep = lk::obj(&e, lk::P0, nullmage_shepherd());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let thopter = lk::obj(&e, lk::P0, ornithopter());
    let opp_ring = lk::obj(&e, lk::P1, sol_ring());
    assert_eq!(pt(&e, shep), (2, 4));

    assert!(lk::offered(&e, nullmage_shepherd(), lk::P0, 0));
    activate(&mut e, lk::P0, nullmage_shepherd(), 0);
    lk::aim(&mut e, &[opp_ring], &[]);
    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected TapN prompt, got {:?}", e.pending());
    };
    assert_eq!((min, max), (4, 4));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![shep, elf, bear, thopter],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    for id in [shep, elf, bear, thopter] {
        assert!(lk::tapped(&e, id));
    }
    assert_eq!(lk::zone_of(&e, opp_ring), Zone::Graveyard);
}

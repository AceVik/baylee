//! `crates/cards/sets/2008/src/mor/mudbutton_clanger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mudbutton_clanger() -> CardIndex {
    card_index("b57e13ac-12fc-4b6a-9ca4-3ffb60c6b6ad")
}

#[test]
fn mudbutton_clanger_kinship_pumps_self_until_end_of_turn() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[mudbutton_clanger()])
            .hand(0, &[festering_goblin()]),
    );
    let clanger = on_battlefield(&e, p0, mudbutton_clanger()).expect("Clanger");
    let top = hand_to_library_top(&mut e, p0, festering_goblin());

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(pt(&e, clanger), (2, 2));

    cross_turn(&mut e, p0, p1);
    assert_eq!(pt(&e, clanger), (1, 1));
}

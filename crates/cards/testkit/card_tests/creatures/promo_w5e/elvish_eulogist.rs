//! `crates/cards/sets/2007/src/lrw/elvish_eulogist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn elvish_eulogist() -> CardIndex {
    card_index("21017dc0-9b79-48b8-8eae-561abfad31d5")
}

#[test]
fn elvish_eulogist_sacrifices_to_gain_life_per_elf_in_graveyard() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[elvish_eulogist()])
            .hand(0, &[llanowar_elves(), llanowar_elves()]),
    );
    let eulogist = on_battlefield(&e, p0, elvish_eulogist()).expect("Eulogist");
    let _ = hand_to_graveyard(&mut e, p0, llanowar_elves());
    let _ = hand_to_graveyard(&mut e, p0, llanowar_elves());

    activate(&mut e, p0, elvish_eulogist(), 0);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(eulogist).expect("sacrificed").zone,
        Zone::Graveyard
    );
    assert_eq!(e.state().players[0].life, 23);
}

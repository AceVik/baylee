//! Araba Mothrider — {1}{W} — Creature — Human Samurai (1/1)
//! "Flying; Bushido 1"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn araba_mothrider() -> CardIndex {
    card_index("d6b54f58-7775-4180-b2e5-1b57da65a409")
}

#[test]
fn araba_mothrider_has_flying_and_bushido_1_when_blocking_or_blocked() {
    let mut e = lk::game(
        4,
        &[araba_mothrider()],
        &[grizzly_bears(), wind_drake()],
        &[],
        &[],
    );
    let mothrider = lk::obj(&e, lk::P0, araba_mothrider());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let drake = lk::obj(&e, lk::P1, wind_drake());
    assert!(keywords(&e, mothrider).contains(KeywordSet::FLYING));

    let blocks = lk::attack(&mut e, &[mothrider]);
    assert!(!lk::may_block(&blocks, bears, mothrider));
    assert!(lk::may_block(&blocks, drake, mothrider));
    lk::block(&mut e, &[(drake, mothrider)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, mothrider), (2, 2));

    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P0, araba_mothrider()).is_some());
    assert!(in_graveyard(&e, lk::P1, wind_drake()).is_some());
}

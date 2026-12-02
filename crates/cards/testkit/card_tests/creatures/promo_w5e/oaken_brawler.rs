//! `crates/cards/sets/2007/src/lrw/oaken_brawler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn oaken_brawler() -> CardIndex {
    card_index("819351c6-b0d6-42dc-9bd9-d1a3851aad7c")
}

#[test]
fn oaken_brawler_clashes_and_grows_if_won() {
    let (mut e, p0, _p1) =
        cr_start(Duel::new(SEED, plains()).hand(0, &[oaken_brawler(), serra_angel()]));
    let _ = hand_to_library_top(&mut e, p0, serra_angel());
    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, oaken_brawler());
    settle_clash(&mut e);

    let brawler = on_battlefield(&e, p0, oaken_brawler()).expect("Oaken Brawler");
    assert_eq!(counters_on(&e, brawler, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, brawler), (3, 5));
}

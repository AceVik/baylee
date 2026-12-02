//! `crates/cards/sets/2008/src/peve/overbeing_of_myth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn overbeing_of_myth() -> CardIndex {
    card_index("5391f601-b778-413f-a31f-9f8b23b40f5c")
}

#[test]
fn overbeing_of_myth_tracks_hand_size_and_draws_extra_card() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[overbeing_of_myth()])
            .hand(0, &[forest(), forest()]),
    );
    let myth = on_battlefield(&e, p0, overbeing_of_myth()).expect("Overbeing");
    assert_eq!(pt(&e, myth), (2, 2));

    cross_turn(&mut e, p0, p1);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(p0)).len(), 4);
    assert_eq!(pt(&e, myth), (4, 4));
}

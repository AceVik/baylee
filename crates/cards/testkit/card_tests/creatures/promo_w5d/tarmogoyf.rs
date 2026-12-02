#[allow(clippy::wildcard_imports)]
use super::*;

fn tarmogoyf() -> CardIndex {
    card_index("45900b2f-f6a9-4c42-9642-008f3c1cf6dd")
}

#[test]
fn tarmogoyf_tracks_card_types_across_all_graveyards() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[tarmogoyf()])
        .hand(0, &[plains(), lightning_bolt(), grizzly_bears()])
        .hand(1, &[sol_ring(), vindicate()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let goyf = on_battlefield(&engine, p0, tarmogoyf()).expect("Tarmogoyf out");
    assert_eq!(pt(&engine, goyf), (0, 1));

    hand_to_graveyard(&mut engine, p0, plains());
    assert_eq!(pt(&engine, goyf), (1, 2));

    hand_to_graveyard(&mut engine, p0, lightning_bolt());
    assert_eq!(pt(&engine, goyf), (2, 3));

    hand_to_graveyard(&mut engine, p1, sol_ring());
    assert_eq!(pt(&engine, goyf), (3, 4));

    hand_to_graveyard(&mut engine, p1, vindicate());
    assert_eq!(pt(&engine, goyf), (4, 5));

    hand_to_graveyard(&mut engine, p0, grizzly_bears());
    assert_eq!(pt(&engine, goyf), (5, 6));
}

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{BATROC_THE_LEAPER, GRIZZLY_BEARS};

#[test]
fn batroc_the_leaper_enters_with_kicked_counters_and_damages_up_to_k_targets() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[GRIZZLY_BEARS])
        .hand(0, &[BATROC_THE_LEAPER])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p1, GRIZZLY_BEARS).unwrap();
    tap_all_mana(&mut engine, p0); // {1}{R} + 2 * {2} -> 2 kicks -> enters as 4/4
    cast_from_hand(&mut engine, p0, BATROC_THE_LEAPER);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!(
            "expected Batroc ETB ChooseTargets, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((min, max), (0, 2));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert!(in_graveyard(&engine, p1, GRIZZLY_BEARS).is_some());
    assert_eq!(engine.state().players[1].life, 16);
}

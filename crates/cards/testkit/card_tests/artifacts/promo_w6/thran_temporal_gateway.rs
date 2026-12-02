//! Thran Temporal Gateway behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn thran_temporal_gateway() -> CardIndex {
    card_index("36282c29-a44b-4156-9441-03aa4bf386a8")
}

fn isamaru_hound_of_konda() -> CardIndex {
    card_index("cfb756dd-6fe1-430a-8f04-8b10cac62a86")
}

fn history_of_benalia() -> CardIndex {
    card_index("c15bb7eb-aaaa-4468-9641-8f706d6137e8")
}

fn divination() -> CardIndex {
    card_index("273b339c-964b-4a18-8eb5-ceb8abcdfd9e")
}

#[test]
fn thran_temporal_gateway_drops_historic_permanents_from_hand_at_instant_speed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                thran_temporal_gateway(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(
            0,
            &[
                isamaru_hound_of_konda(),
                history_of_benalia(),
                sol_ring(),
                hill_giant(),
                divination(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::PassPriority)
        .expect("P1 passes");

    let isamaru = in_hand(&engine, p0, isamaru_hound_of_konda()).expect("Isamaru in hand");
    let saga = in_hand(&engine, p0, history_of_benalia()).expect("Saga in hand");
    let ring = in_hand(&engine, p0, sol_ring()).expect("Sol Ring in hand");
    let giant = in_hand(&engine, p0, hill_giant()).expect("Hill Giant in hand");
    let sorcery = in_hand(&engine, p0, divination()).expect("Divination in hand");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, thran_temporal_gateway(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards { options, min, .. } = engine.pending().clone() else {
        panic!("expected ChooseCards, got {:?}", engine.pending());
    };
    assert_eq!(min, 0);
    assert!(
        options.contains(&isamaru),
        "legendary permanent is historic"
    );
    assert!(options.contains(&saga), "Saga is historic");
    assert!(options.contains(&ring), "artifact is historic");
    assert!(!options.contains(&giant), "nonhistoric creature excluded");
    assert!(!options.contains(&sorcery), "nonpermanent spell excluded");

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![isamaru],
            },
        )
        .expect("put Isamaru onto battlefield");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, isamaru_hound_of_konda()).is_some());
}

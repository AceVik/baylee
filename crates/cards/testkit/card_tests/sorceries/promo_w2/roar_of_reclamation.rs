//! `Roar of Reclamation` (`5DN`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn roar_of_reclamation() -> CardIndex {
    card_index("a4372c4c-3577-43ca-a801-1f2bd1488a2f")
}

/// `Roar of Reclamation` returns all artifact cards from each player's
/// graveyard to the battlefield under their owners' control while leaving
/// non-artifact cards in graveyards.
#[test]
fn roar_of_reclamation_returns_all_graveyard_artifacts_for_each_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(); 7])
        .hand(
            0,
            &[roar_of_reclamation(), sol_ring(), index::GRIZZLY_BEARS],
        )
        .hand(1, &[ornithopter(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_ring = hand_to_graveyard(&mut engine, p0, sol_ring());
    let p0_bear = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let p1_thopter = hand_to_graveyard(&mut engine, p1, ornithopter());
    let p1_plains = hand_to_graveyard(&mut engine, p1, plains());

    cast_from_hand(&mut engine, p0, roar_of_reclamation());
    pass_until(&mut engine, |e| at_rest(e, p0));

    let ring = engine.state().object(p0_ring).unwrap();
    assert_eq!(ring.zone, Zone::Battlefield);
    assert_eq!(ring.controller, p0);

    let thopter = engine.state().object(p1_thopter).unwrap();
    assert_eq!(thopter.zone, Zone::Battlefield);
    assert_eq!(thopter.controller, p1);

    assert_eq!(
        engine.state().object(p0_bear).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(
        engine.state().object(p1_plains).unwrap().zone,
        Zone::Graveyard
    );
}

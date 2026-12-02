//! `Allied Strategies` (`PLS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn allied_strategies() -> CardIndex {
    card_index("a5ce2ccd-8c78-4749-8854-cb5fa5f4738e")
}

/// `Allied Strategies` counts distinct basic land types controlled by the
/// targeted player (dual lands contribute both types, duplicates do not double
/// count, and targeting an opponent counts their lands rather than yours).
#[test]
fn allied_strategies_draws_for_target_players_domain_count() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Target self with Plains + Island + Island + Badlands (Swamp/Mountain) = 4 types.
    let mut self_game = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), plains(), badlands(), island()])
        .battlefield(1, &[forest()])
        .hand(0, &[allied_strategies()])
        .start();
    keep_mulligans(&mut self_game);
    reach_main_phase(&mut self_game, p0);

    let lib_before = library_size(&self_game, p0);
    cast_from_hand(&mut self_game, p0, allied_strategies());
    let Pending::ChoosePlayer { options, .. } = self_game.pending().clone() else {
        panic!("expected ChoosePlayer, got {:?}", self_game.pending());
    };
    assert!(options.contains(&p0) && options.contains(&p1));
    self_game.apply(p0, PlayerAction::ChoosePlayer(p0)).unwrap();
    pass_until(&mut self_game, |e| at_rest(e, p0));

    assert_eq!(
        library_size(&self_game, p0),
        lib_before - 4,
        "Plains + Island + Swamp + Mountain = 4 distinct basic land types"
    );
    assert_eq!(
        self_game.state().zones.list(ZoneLocation::Hand(p0)).len(),
        4
    );

    // Target opponent who controls only a single Forest -> opponent draws 1.
    let mut opp_game = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), plains(), badlands(), island()])
        .battlefield(1, &[forest()])
        .hand(0, &[allied_strategies()])
        .start();
    keep_mulligans(&mut opp_game);
    reach_main_phase(&mut opp_game, p0);

    let p1_lib = library_size(&opp_game, p1);
    let p0_lib = library_size(&opp_game, p0);
    cast_from_hand(&mut opp_game, p0, allied_strategies());
    opp_game.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut opp_game, |e| at_rest(e, p0));

    assert_eq!(library_size(&opp_game, p1), p1_lib - 1);
    assert_eq!(library_size(&opp_game, p0), p0_lib);
}

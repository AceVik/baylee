use super::*;
use crate::{sba, win::Victor};

#[test]
fn concession_before_keep_retains_every_winning_ally() {
    let mut game = table(C).start();
    game.apply(A, PlayerAction::Concede).unwrap();
    assert_eq!(game.pending().asked(), Some(C));
    game.apply(C, PlayerAction::Concede).unwrap();
    let Pending::GameOver(result) = game.pending() else {
        panic!("solo player left")
    };
    let winner = result.winner.unwrap();
    assert_eq!(winner, Victor::Team(2));
    for p in &game.state.players {
        assert_eq!(winner.includes(p.id, p.team), p.id != C);
    }

    let mut game = table(C).start();
    for ally in [B, D, A] {
        game.apply(ally, PlayerAction::Concede).unwrap();
    }
    assert!(matches!(game.pending(),Pending::GameOver(r) if r.winner==Some(Victor::Team(1))));
}

#[test]
fn life_poison_commander_and_empty_library_are_individual() {
    for loss in 0..4 {
        let mut game = table(A).start();
        keep_mulligans(&mut game);
        main_phase(&mut game, 2);
        let player = &mut game.state.players[1];
        match loss {
            0 => player.life = 0,
            1 => player.poison = 10,
            2 => player.commander_damage.push((ObjectId::NO_SOURCE, 21)),
            _ => player.tried_empty_draw = true,
        }
        sba::run(&mut game.state, &RegistryLookup);
        assert!(game.state.has_left(B), "loss {loss}");
        assert_eq!(game.state.turn.active, C);
        assert!(!game.state.has_left(C) && !game.state.has_left(D));
        assert!(game.game_result().is_none());
        assert!(sba::lose_by_effect(&mut game.state, D));
        assert!(game.game_result().is_none());
        assert!(sba::lose_by_effect(&mut game.state, C));
        assert_eq!(game.game_result().unwrap().winner, Some(Victor::Team(1)));
    }
}

#[test]
fn simultaneous_last_losses_draw_and_an_effect_can_win_for_the_team() {
    let mut game = table(A).start();
    keep_mulligans(&mut game);
    for p in &mut game.state.players {
        p.life = 0;
    }
    sba::run(&mut game.state, &RegistryLookup);
    assert!(game.game_result().unwrap().winner.is_none());

    let mut game = table(B).start();
    keep_mulligans(&mut game);
    game.apply(C, PlayerAction::Concede).unwrap();
    game.state.win_by_effect(D);
    assert_eq!(game.game_result().unwrap().winner, Some(Victor::Team(2)));
}

#[test]
fn leaving_mid_cleanup_does_not_expose_the_other_discards() {
    let hand = [basic_forest(); 7];
    let mut game = table(A)
        .hand(1, &hand)
        .hand(2, &hand)
        .hand(3, &hand)
        .start();
    keep_mulligans(&mut game);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::DiscardChoice { player: B, .. })
    });
    let discard = |g: &Game, p| PlayerAction::ChooseObjects {
        objects: vec![g.state.zones.list(ZoneLocation::Hand(p))[0]],
    };
    game.apply(B, discard(&game, B)).unwrap();
    game.apply(C, PlayerAction::Concede).unwrap();
    assert_eq!(game.pending().asked(), Some(D));
    assert_eq!(hands(&game)[1], 8);
    game.apply(D, discard(&game, D)).unwrap();
    assert_eq!((hands(&game)[1], hands(&game)[3]), (7, 7));
}

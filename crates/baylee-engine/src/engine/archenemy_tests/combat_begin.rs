use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, KITT_KANTO_MAYHEM_DIVA, PEACE_IN_OUR_TIME};

fn setup(boss: &[baylee_core::ids::CardIndex]) -> Game {
    let mut game = table(A)
        .battlefield(0, boss)
        .battlefield(1, &[GRIZZLY_BEARS])
        .battlefield(2, &[GRIZZLY_BEARS])
        .battlefield(3, &[GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut game);
    game
}

fn order(game: &mut Game) {
    pass_until(game, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange {
        player: A, cards, ..
    } = game.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(cards.len(), 3);
    game.apply(A, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
}

#[test]
fn peace_in_our_time_only_stops_the_ally_who_took_the_draw() {
    let mut game = setup(&[PEACE_IN_OUR_TIME]);
    order(&mut game);
    let mut asked = Vec::new();
    for _ in 0..3 {
        pass_until(&mut game, |e| matches!(e.pending(), Pending::YesNo { .. }));
        let who = game.pending().asked().unwrap();
        asked.push(who);
        game.apply(who, PlayerAction::YesNo(who == D)).unwrap();
    }
    asked.sort_unstable();
    assert_eq!(asked, [B, C, D]);
    assert_eq!(hands(&game)[1..], [1, 1, 2]);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let Pending::ChooseAttackers { attackers, .. } = game.pending() else {
        unreachable!()
    };
    assert_eq!(attackers.len(), 2);
    assert!(
        attackers
            .iter()
            .all(|&id| game.state().object(id).unwrap().controller != D)
    );
}

#[test]
fn kitt_kanto_keeps_each_turn_subject_when_the_controller_pays() {
    let mut board = vec![GRIZZLY_BEARS; 5];
    board.push(KITT_KANTO_MAYHEM_DIVA);
    let mut game = setup(&board);
    pass_until(&mut game, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    game.apply(A, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    order(&mut game);
    let mut targets = Vec::new();
    for _ in 0..3 {
        pass_until(&mut game, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, .. } = game.pending() else {
            unreachable!()
        };
        game.apply(
            A,
            PlayerAction::ChooseObjects {
                objects: options[..2].to_vec(),
            },
        )
        .unwrap();
        pass_until(&mut game, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = game.pending().clone() else {
            unreachable!()
        };
        assert_eq!(options.len(), 1);
        targets.push(game.state().object(options[0]).unwrap().controller);
        game.apply(A, PlayerAction::ChooseObjects { objects: options })
            .unwrap();
    }
    targets.sort_unstable();
    assert_eq!(targets, [B, C, D]);
}

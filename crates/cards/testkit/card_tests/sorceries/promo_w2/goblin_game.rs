//! `Goblin Game` (`PLS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn goblin_game() -> CardIndex {
    card_index("4a10c945-ad8b-47b6-8cbd-7b4e2612a9b0")
}

/// `Goblin Game` has each player secretly choose a positive integer (>= 1),
/// lose that much life, and then every player tied for the fewest loses half
/// their remaining life rounded up.
#[test]
fn goblin_game_loses_chosen_life_and_halves_lowest_rounded_up_including_ties() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Distinct choices: P0 chooses 5 (20 -> 15), P1 chooses 3 (20 -> 17 -> 17 - ceil(17/2) = 8).
    let mut distinct = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 7])
        .hand(0, &[goblin_game()])
        .start();
    keep_mulligans(&mut distinct);
    reach_main_phase(&mut distinct, p0);

    cast_from_hand(&mut distinct, p0, goblin_game());
    pass_until(&mut distinct, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    let Pending::ChooseNumber { player, min, .. } = distinct.pending().clone() else {
        unreachable!()
    };
    assert_eq!((player, min), (p0, 1));
    assert!(
        distinct.apply(p0, PlayerAction::ChooseNumber(0)).is_err(),
        "must hide at least one item"
    );
    distinct.apply(p0, PlayerAction::ChooseNumber(5)).unwrap();

    let Pending::ChooseNumber { player, min, .. } = distinct.pending().clone() else {
        panic!("expected P1 number choice, got {:?}", distinct.pending());
    };
    assert_eq!((player, min), (p1, 1));
    distinct.apply(p1, PlayerAction::ChooseNumber(3)).unwrap();
    pass_until(&mut distinct, |e| at_rest(e, p0));

    assert_eq!(life_of(&distinct, p0), 15);
    assert_eq!(life_of(&distinct, p1), 8, "20 - 3 = 17, then 17 - 9 = 8");

    // Tied for fewest: both choose 1 -> both go 20 -> 19 -> 19 - ceil(19/2) = 9.
    let mut tied = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 7])
        .hand(0, &[goblin_game()])
        .start();
    keep_mulligans(&mut tied);
    reach_main_phase(&mut tied, p0);

    cast_from_hand(&mut tied, p0, goblin_game());
    pass_until(&mut tied, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    tied.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
    tied.apply(p1, PlayerAction::ChooseNumber(1)).unwrap();
    pass_until(&mut tied, |e| at_rest(e, p0));

    assert_eq!(life_of(&tied, p0), 9);
    assert_eq!(life_of(&tied, p1), 9);
}

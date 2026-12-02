//! `Browbeat` (`JUD`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn browbeat() -> CardIndex {
    card_index("11cd0c42-4148-4d82-9172-b1a1967fe319")
}

/// `Browbeat` draws three cards for target player unless any player chooses to
/// take 5 damage from `Browbeat`.
#[test]
fn browbeat_draws_three_unless_any_player_takes_five_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Branch 1: nobody pays -> target player draws 3 cards.
    let mut draw = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 3])
        .hand(0, &[browbeat()])
        .start();
    keep_mulligans(&mut draw);
    reach_main_phase(&mut draw, p0);

    let lib_before = library_size(&draw, p0);
    cast_from_hand(&mut draw, p0, browbeat());
    draw.apply(p0, PlayerAction::ChoosePlayer(p0)).unwrap();

    pass_until(&mut draw, |e| matches!(e.pending(), Pending::YesNo { .. }));
    draw.apply(p0, PlayerAction::YesNo(false)).unwrap();
    draw.apply(p1, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut draw, |e| at_rest(e, p0));

    assert_eq!(life_of(&draw, p0), 20);
    assert_eq!(life_of(&draw, p1), 20);
    assert_eq!(library_size(&draw, p0), lib_before - 3);
    assert_eq!(draw.state().zones.list(ZoneLocation::Hand(p0)).len(), 3);

    // Branch 2: P1 takes 5 damage -> P0 draws 0 cards.
    let mut burn = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 3])
        .hand(0, &[browbeat()])
        .start();
    keep_mulligans(&mut burn);
    reach_main_phase(&mut burn, p0);

    let lib_before = library_size(&burn, p0);
    cast_from_hand(&mut burn, p0, browbeat());
    burn.apply(p0, PlayerAction::ChoosePlayer(p0)).unwrap();

    pass_until(&mut burn, |e| matches!(e.pending(), Pending::YesNo { .. }));
    burn.apply(p0, PlayerAction::YesNo(false)).unwrap();
    burn.apply(p1, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut burn, |e| at_rest(e, p0));

    assert_eq!(life_of(&burn, p0), 20);
    assert_eq!(life_of(&burn, p1), 15);
    assert_eq!(library_size(&burn, p0), lib_before);
    assert!(burn.state().zones.list(ZoneLocation::Hand(p0)).is_empty());
}

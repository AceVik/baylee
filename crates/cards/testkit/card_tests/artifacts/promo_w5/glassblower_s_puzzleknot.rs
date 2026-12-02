//! `cards/artifacts/.../glassblower_s_puzzleknot.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glassblower_s_puzzleknot() -> CardIndex {
    card_index("0fbe0610-8565-4910-bf35-2c10e38b633a")
}

/// ETB and `{2}{U}`, Sacrifice each scry 2 and grant `{E}{E}`.
#[test]
fn glassblower_s_puzzleknot_scries_two_and_grants_two_energy_twice() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .hand(0, &[glassblower_s_puzzleknot()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Cast Glassblower's Puzzleknot ({2}) -> ETB scry 2 + 2 {E}.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    cast_with_floating(&mut engine, p0, glassblower_s_puzzleknot());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, piles, .. } = engine.pending().clone() else {
        panic!("expected scry 2 arrangement");
    };
    assert_eq!(cards.len(), 2);
    assert_eq!(piles, scry_piles(2));
    let bottomed = cards[0];
    let kept_on_top = cards[1];
    engine.apply(p0, look_answer(&cards, &[bottomed])).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].energy, 2);
    let lib = engine.state().zones.list(ZoneLocation::Library(p0));
    assert_eq!(lib[0], bottomed);
    assert_eq!(lib.last().copied(), Some(kept_on_top));

    // 2. Activate `{2}{U}`, Sacrifice -> scry 2 and gain another 2 {E}.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, glassblower_s_puzzleknot(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards: second, .. } = engine.pending().clone() else {
        panic!("expected second scry 2");
    };
    engine.apply(p0, look_answer(&second, &[])).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].energy, 4);
    assert!(on_battlefield(&engine, p0, glassblower_s_puzzleknot()).is_none());
}

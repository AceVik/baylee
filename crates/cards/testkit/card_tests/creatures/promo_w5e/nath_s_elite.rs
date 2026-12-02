//! `crates/cards/sets/2007/src/lrw/nath_s_elite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nath_s_elite() -> CardIndex {
    card_index("2445fb97-a9c9-4078-8a8e-64b8c3951c4a")
}

#[test]
fn nath_s_elite_clashes_and_lures_all_able_blockers() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(1, &[serra_angel(), llanowar_elves()])
            .hand(0, &[nath_s_elite(), serra_angel()]),
    );
    let _ = hand_to_library_top(&mut e, p0, serra_angel());
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, nath_s_elite());
    settle_clash(&mut e);

    let elite = on_battlefield(&e, p0, nath_s_elite()).expect("Nath's Elite");
    assert_eq!(pt(&e, elite), (5, 3));

    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(elite, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { obeying, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert_eq!(obeying.len(), 2);
}

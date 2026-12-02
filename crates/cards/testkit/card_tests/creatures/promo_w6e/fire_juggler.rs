//! `crates/cards/sets/2008/src/mor/fire_juggler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fire_juggler() -> CardIndex {
    card_index("dd1b4235-f053-4c46-8993-ae8d7860a0f3")
}

#[test]
fn fire_juggler_clashes_on_block_and_burns_blockers_on_win() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[fire_juggler()])
            .battlefield(1, &[serra_angel()])
            .hand(0, &[earth_elemental()]),
    );
    let juggler = on_battlefield(&e, p0, fire_juggler()).expect("Juggler");
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    let _ = hand_to_library_top(&mut e, p0, earth_elemental());

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(juggler, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(angel, juggler)],
        },
    )
    .unwrap();
    settle_clash(&mut e);

    assert_eq!(
        e.state().object(angel).expect("burned Angel").zone,
        Zone::Graveyard
    );
    finish_combat(&mut e);
    assert_eq!(
        e.state().object(juggler).expect("Juggler survived").zone,
        Zone::Battlefield
    );
}

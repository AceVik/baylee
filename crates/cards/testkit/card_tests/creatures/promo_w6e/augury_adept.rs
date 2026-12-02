//! `crates/cards/sets/2008/src/shm/augury_adept.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn augury_adept() -> CardIndex {
    card_index("be5a65fd-0d06-4771-bee7-0e42cc9871da")
}

#[test]
fn augury_adept_draws_revealed_top_and_gains_mana_value_life() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[augury_adept()])
            .hand(0, &[serra_angel()]),
    );
    let adept = on_battlefield(&e, p0, augury_adept()).expect("Adept");
    let angel = hand_to_library_top(&mut e, p0, serra_angel());

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(adept, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);

    assert_eq!(e.state().players[1].life, 18);
    assert_eq!(e.state().object(angel).expect("to hand").zone, Zone::Hand);
    assert_eq!(e.state().players[0].life, 25);
}

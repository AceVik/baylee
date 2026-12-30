#[test]
fn fathom_fleet_captain_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::FATHOM_FLEET_CAPTAIN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let attacker = lk::obj(&e, P0, card);
    assert!(lk::attackers_offered(&mut e).contains(&attacker));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(attacker, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    assert_eq!(tokens_of(&e, P0).len(), 1);
}

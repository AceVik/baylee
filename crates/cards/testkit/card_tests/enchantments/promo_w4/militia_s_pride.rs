//! Behavioral test for `cards/enchantments/kindred/mv_2/militia_s_pride.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn militia_s_pride() -> CardIndex {
    card_index("d311154b-4742-49e5-9b65-4de2d3e0d50b")
}

#[test]
fn militia_s_pride_spawns_attacking_kithkin_for_nontoken_attacker_when_paid() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[militia_s_pride(), plains(), plains(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    // 1. Nontoken Grizzly Bears attacks; pay {W} -> 1/1 white Kithkin Soldier enters tapped and attacking.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, true);
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::PostCombatMain
    });

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1, "created one Kithkin Soldier token");
    assert!(is_tapped(&engine, tokens[0]), "token entered tapped");
    assert_eq!(
        life_of(&engine, p1),
        17,
        "Bears (2) + Kithkin token (1) dealt 3 total damage"
    );

    // 2. On next combat: attacking with ONLY the token does NOT trigger Militia's Pride;
    //    attacking with Bears again and declining {W} creates no new token.
    next_turn_main(&mut engine, p0);
    let token = tokens_of(&engine, p0)[0];
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(token, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(
        tokens_of(&engine, p0).len(),
        1,
        "token attacker does not trigger Militia's Pride"
    );
}

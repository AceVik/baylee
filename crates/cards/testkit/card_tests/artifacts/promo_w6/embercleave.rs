//! Embercleave behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn embercleave() -> CardIndex {
    card_index("4d6120d6-fcce-40bc-9fc6-e1f5beb6c728")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn embercleave_flashes_with_attacker_discount_attaches_and_grants_double_strike_trample() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                benalish_hero(),
                benalish_hero(),
                mountain(),
                mountain(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[embercleave()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let heroes = all_on_battlefield(&engine, p0, benalish_hero());
    assert_eq!(heroes.len(), 2);
    let hero_a = heroes[0];
    let hero_b = heroes[1];

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (hero_a, Defender::Player(p1)),
                    (hero_b, Defender::Player(p1)),
                ],
            },
        )
        .expect("declare two attackers");

    // During Declare Attackers step, Flash allows casting Embercleave for {2}{R}{R} ({4}{R}{R} - {2}).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, embercleave());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero_a],
                players: Vec::new(),
            },
        )
        .expect("attach Embercleave to Hero A");
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );

    let cleave = on_battlefield(&engine, p0, embercleave()).expect("Embercleave on board");
    assert_eq!(
        engine.state().object(cleave).unwrap().attached_to,
        Some(hero_a)
    );
    assert_eq!(pt(&engine, hero_a), (2, 2));
    assert!(
        keywords(&engine, hero_a).contains(KeywordSet::DOUBLE_STRIKE.union(KeywordSet::TRAMPLE))
    );

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("unblocked");
    pass_until(&mut engine, stack_is_empty);

    // Hero A (2/2 double strike = 4) + Hero B (1/1 = 1) = 5 total combat damage.
    assert_eq!(engine.state().players[1].life, 15);
}

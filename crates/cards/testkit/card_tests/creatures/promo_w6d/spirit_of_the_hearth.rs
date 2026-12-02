//! Behavioral tests for Spirit of the Hearth.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spirit_of_the_hearth() -> CardIndex {
    card_index("30cd69a8-7893-4075-94ca-04450ff821d3")
}

#[test]
fn spirit_of_the_hearth_grants_controller_hexproof_until_it_leaves() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[spirit_of_the_hearth()])
        .battlefield(1, &[mountain(), mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let spirit = on_battlefield(&engine, p0, spirit_of_the_hearth()).expect("spirit on board");
    assert_eq!(pt(&engine, spirit), (4, 5));
    assert!(keywords(&engine, spirit).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets {
        player_options,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Lightning Bolt target choice");
    };
    assert!(!player_options.contains(&p0), "hexproof protects p0");
    assert!(player_options.contains(&p1), "opponent can target self");
    assert!(options.contains(&spirit), "Spirit itself lacks hexproof");

    // Targeting p0 directly fails; aiming at p1 succeeds and leaves p0 at 20.
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p0],
                },
            )
            .is_err()
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 20);
    assert_eq!(engine.state().players[1].life, 17);
}

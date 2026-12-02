//! `Geth's Verdict` — `{B}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn geth_s_verdict() -> CardIndex {
    card_index("0f575f18-4606-4b85-9a90-07f8d8d46d06")
}

/// Oracle: "Target player sacrifices a creature of their choice and loses 1 life."
#[test]
fn geth_s_verdict_makes_target_player_sacrifice_a_creature_and_lose_one_life() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[geth_s_verdict(), geth_s_verdict()])
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // First Verdict targeting P1: P1 chooses to sacrifice Grizzly Bears and loses 1 life.
    cast_from_hand(&mut engine, p0, geth_s_verdict());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    let mut asked_p1 = false;
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            player, options, ..
        } => {
            assert_eq!(
                *player, p1,
                "targeted player chooses which creature to sacrifice"
            );
            assert!(options.contains(&bears));
            assert!(options.contains(&giant));
            asked_p1 = true;
            Some(PlayerAction::ChooseObjects {
                objects: vec![bears],
            })
        }
        _ => None,
    });

    assert!(asked_p1);
    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Battlefield);
    assert_eq!(life_of(&engine, p1), 19);

    // Bury P1's remaining creature, then cast second Verdict: still loses 1 life with no creature.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    bury(&mut engine, &[giant]);
    cast_from_hand(&mut engine, p0, geth_s_verdict());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 18);
}

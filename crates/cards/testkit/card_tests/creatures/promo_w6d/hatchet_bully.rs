//! Behavioral tests for Hatchet Bully.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hatchet_bully() -> CardIndex {
    card_index("860affd6-8f48-4630-b613-d147299b0355")
}

#[test]
fn hatchet_bully_places_minus_counter_cost_and_deals_two_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[hatchet_bully(), gray_ogre(), mountain(), forest(), forest()],
        )
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bully = on_battlefield(&engine, p0, hatchet_bully()).expect("bully on board");
    let ally_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ally ogre on board");
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("opp ogre on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, hatchet_bully(), 0);

    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseCards { options, .. } => {
                assert!(options.contains(&ally_ogre));
                assert!(
                    !options.contains(&opp_ogre),
                    "cost only accepts your creatures"
                );
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![ally_ogre],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseTargets { .. } => {
                aim_at(&mut engine, p0, opp_ogre);
            }
            _ => break,
        }
    }

    assert!(is_tapped(&engine, bully));
    assert_eq!(counters_on(&engine, ally_ogre, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, ally_ogre), (1, 1));

    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}

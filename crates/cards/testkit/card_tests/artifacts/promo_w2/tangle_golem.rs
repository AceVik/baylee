#[allow(clippy::wildcard_imports)]
use super::*;

fn tangle_golem() -> CardIndex {
    card_index("733c6e30-3c0c-41f0-b1e9-4c2eb76f7b82")
}

#[test]
fn tangle_golem_reduces_cost_only_for_forests_you_control() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[forest(), forest(), forest()])
        .hand(0, &[tangle_golem(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let golem_card = in_hand(&engine, p0, tangle_golem()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(
        !priority_offer(&engine).castable.contains(&golem_card),
        "3 own Forests reduce cost from 7 to 4; opponent Forests do not count"
    );

    let fourth_forest = play_land(&mut engine, p0, forest());
    assert!(
        priority_offer(&engine).castable.contains(&golem_card),
        "4 own Forests reduce cost to 3, matching floating mana"
    );

    cast_with_floating(&mut engine, p0, tangle_golem());
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, fourth_forest));
    let golem = on_battlefield(&engine, p0, tangle_golem()).unwrap();
    assert_eq!(pt(&engine, golem), (5, 4));
    let ty = types(&engine, golem);
    assert!(ty.contains(TypeSet::ARTIFACT));
    assert!(ty.contains(TypeSet::CREATURE));

    assert!(walk_to_own_main(&mut engine, p0));
    let blocks = attack_and_collect_blocks(&mut engine, golem, p1);
    assert!(blocks.legal_blockers.is_empty());
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 15);
}

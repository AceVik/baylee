#[allow(clippy::wildcard_imports)]
use super::*;

fn spire_golem() -> CardIndex {
    card_index("bfdc6bbc-7402-40ae-91be-658afca2f145")
}

#[test]
fn spire_golem_affinity_for_own_islands_and_flying() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[island(), island()])
        .hand(0, &[spire_golem(), island()])
        .battlefield(1, &[island(), island(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 2 own Islands -> {4}, uncastable with 2 lands; 3rd Island -> {3}, castable on 3 lands!
    let golem_hand = in_hand(&engine, p0, spire_golem()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(!priority_offer(&engine).castable.contains(&golem_hand));

    let third = play_land(&mut engine, p0, island());
    assert!(!priority_offer(&engine).castable.contains(&golem_hand));
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: third })
        .unwrap();
    assert!(priority_offer(&engine).castable.contains(&golem_hand));
    cast_with_floating(&mut engine, p0, spire_golem());
    pass_until(&mut engine, stack_is_empty);

    let golem = on_battlefield(&engine, p0, spire_golem()).unwrap();
    assert!(keywords(&engine, golem).contains(KeywordSet::FLYING));
    assert_eq!(pt(&engine, golem), (2, 4));

    advance_to_next_own_main(&mut engine, p0);
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let blocks = attack_and_collect_blocks(&mut engine, golem, p1);
    assert!(!legends_kit::may_block(&blocks, ogre, golem));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);
}

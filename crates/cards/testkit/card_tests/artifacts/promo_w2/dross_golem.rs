#[allow(clippy::wildcard_imports)]
use super::*;

fn dross_golem() -> CardIndex {
    card_index("336d51cf-dcb3-4257-bd6c-926820a2f9de")
}

#[test]
fn dross_golem_affinity_for_own_swamps_reduces_cost_and_fear_evades() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[swamp(), swamp()])
        .hand(0, &[dross_golem(), swamp()])
        .battlefield(1, &[swamp(), swamp(), gray_ogre(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // With 2 own Swamps (and 2 opponent Swamps ignored), Dross Golem costs {3}: uncastable on 2 lands.
    let golem_hand = in_hand(&engine, p0, dross_golem()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(!priority_offer(&engine).castable.contains(&golem_hand));

    // Playing a 3rd Swamp reduces cost to {2}, castable with the 2 already floating (3rd Swamp stays untapped).
    let third = play_land(&mut engine, p0, swamp());
    assert!(priority_offer(&engine).castable.contains(&golem_hand));
    cast_with_floating(&mut engine, p0, dross_golem());
    assert!(!is_tapped(&engine, third));
    pass_until(&mut engine, stack_is_empty);

    let golem = on_battlefield(&engine, p0, dross_golem()).unwrap();
    assert_eq!(pt(&engine, golem), (3, 2));
    assert!(keywords(&engine, golem).contains(KeywordSet::FEAR));

    advance_to_next_own_main(&mut engine, p0);
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let thopter = on_battlefield(&engine, p1, ornithopter()).unwrap();
    let blocks = attack_and_collect_blocks(&mut engine, golem, p1);
    assert!(!legends_kit::may_block(&blocks, ogre, golem));
    assert!(legends_kit::may_block(&blocks, thopter, golem));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 17);
}

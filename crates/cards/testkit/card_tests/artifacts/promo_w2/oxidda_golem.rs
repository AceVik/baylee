#[allow(clippy::wildcard_imports)]
use super::*;

fn oxidda_golem() -> CardIndex {
    card_index("9c51d843-d155-44ed-ab1f-dfa2ff848f53")
}

#[test]
fn oxidda_golem_affinity_for_own_mountains_and_haste() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), mountain()])
        .hand(0, &[oxidda_golem(), mountain()])
        .battlefield(1, &[mountain(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Only own Mountains reduce cost: 2 Mountains -> {4}, uncastable on 2 lands.
    let golem_hand = in_hand(&engine, p0, oxidda_golem()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(!priority_offer(&engine).castable.contains(&golem_hand));

    let third = play_land(&mut engine, p0, mountain());
    assert!(!priority_offer(&engine).castable.contains(&golem_hand));
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: third })
        .unwrap();
    assert!(priority_offer(&engine).castable.contains(&golem_hand));
    cast_with_floating(&mut engine, p0, oxidda_golem());
    pass_until(&mut engine, stack_is_empty);

    let golem = on_battlefield(&engine, p0, oxidda_golem()).unwrap();
    assert!(keywords(&engine, golem).contains(KeywordSet::HASTE));
    assert_eq!(pt(&engine, golem), (3, 2));

    // Haste lets it attack the turn it entered.
    let _ = attack_and_collect_blocks(&mut engine, golem, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 17);
}

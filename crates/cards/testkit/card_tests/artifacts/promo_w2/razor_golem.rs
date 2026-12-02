#[allow(clippy::wildcard_imports)]
use super::*;

fn razor_golem() -> CardIndex {
    card_index("c7b2188a-7571-48b8-ac66-ca741bf2e779")
}

#[test]
fn razor_golem_affinity_for_own_plains_and_vigilance() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), plains()])
        .hand(0, &[razor_golem(), plains()])
        .battlefield(1, &[plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 2 own Plains -> {4}, uncastable on 2 lands; 3rd Plains -> {3}, castable!
    let golem_hand = in_hand(&engine, p0, razor_golem()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(!priority_offer(&engine).castable.contains(&golem_hand));

    let third = play_land(&mut engine, p0, plains());
    assert!(!priority_offer(&engine).castable.contains(&golem_hand));
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: third })
        .unwrap();
    assert!(priority_offer(&engine).castable.contains(&golem_hand));
    cast_with_floating(&mut engine, p0, razor_golem());
    pass_until(&mut engine, stack_is_empty);

    let golem = on_battlefield(&engine, p0, razor_golem()).unwrap();
    assert!(keywords(&engine, golem).contains(KeywordSet::VIGILANCE));
    assert_eq!(pt(&engine, golem), (3, 4));

    advance_to_next_own_main(&mut engine, p0);
    let _ = attack_and_collect_blocks(&mut engine, golem, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);

    assert_eq!(legends_kit::life(&engine, p1), 17);
    assert!(
        !is_tapped(&engine, golem),
        "Vigilance keeps Razor Golem untapped"
    );
}

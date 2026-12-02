//! `cards/instants/promo_w2b/fatal_frenzy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn fatal_frenzy() -> CardIndex {
    card_index("332ccaac-e3f2-4c49-824b-ebbef8a81447")
}

#[test]
fn fatal_frenzy_doubles_power_grants_trample_and_sacrifices_at_end_step() {
    let mut engine = lk::game(
        SEED,
        &[index::CRAW_WURM],
        &[llanowar_elves()],
        &[fatal_frenzy()],
        &[],
    );
    let wurm = lk::obj(&engine, lk::P0, index::CRAW_WURM);
    let elves = lk::obj(&engine, lk::P1, llanowar_elves());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, lk::P0, fatal_frenzy());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected creature you control target choice");
    };
    assert!(options.contains(&wurm));
    assert!(!options.contains(&elves), "opponent creature excluded");
    lk::aim(&mut engine, &[wurm], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, wurm), (12, 4));
    assert!(keywords(&engine, wurm).contains(KeywordSet::TRAMPLE));

    // Attack P1 and get blocked by 1/1 Llanowar Elves -> 11 trample damage to P1.
    let _ = lk::attack(&mut engine, &[wurm]);
    lk::block(&mut engine, &[(elves, wurm)]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 9);
    assert!(in_graveyard(&engine, lk::P1, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, lk::P0, index::CRAW_WURM).is_some());

    // At the beginning of the next end step, Craw Wurm is sacrificed.
    reach_their_main_phase(&mut engine, lk::P0);
    assert!(on_battlefield(&engine, lk::P0, index::CRAW_WURM).is_none());
    assert!(in_graveyard(&engine, lk::P0, index::CRAW_WURM).is_some());
}

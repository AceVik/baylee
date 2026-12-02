//! `cards/instants/promo_w2b/word_of_seizing.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn word_of_seizing() -> CardIndex {
    card_index("b80d2841-03b0-42d3-ac9b-51e793b1dc24")
}

#[test]
fn word_of_seizing_split_second_untaps_steals_and_grants_haste_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::CRAW_WURM, mountain()],
        &[word_of_seizing()],
        &[shock()],
    );
    let wurm = lk::obj(&engine, lk::P1, index::CRAW_WURM);
    let p1_mtn = lk::obj(&engine, lk::P1, mountain());
    let p1_shock = in_hand(&engine, lk::P1, shock()).unwrap();

    // Walk to P1's turn so P1 attacks and taps Craw Wurm, then finish P1's combat.
    reach_their_main_phase(&mut engine, lk::P0);
    kit::attack_on_their_turn(&mut engine, lk::P1, &[wurm], lk::P0);
    lk::through_combat(&mut engine);
    assert!(lk::tapped(&engine, wurm));

    // P0 casts Word of Seizing on Turn 3 while Craw Wurm is tapped from Turn 2's attack.
    pass_until(&mut engine, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    assert!(lk::tapped(&engine, wurm), "Craw Wurm is still tapped from attacking on Turn 2");

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut engine, lk::P0, word_of_seizing());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected permanent target choice");
    };
    assert!(options.contains(&wurm) && options.contains(&p1_mtn));
    lk::aim(&mut engine, &[wurm], &[]);

    // Split second blocks Shock in response.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    lk::float(&mut engine, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(!lk::castable(&engine, lk::P1, p1_shock));
    lk::settle(&mut engine);

    assert!(!lk::tapped(&engine, wurm), "Word of Seizing untaps target permanent");
    assert!(keywords(&engine, wurm).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut engine, &[wurm]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 14);

    // Control returns to P1 at cleanup.
    reach_their_main_phase(&mut engine, lk::P0);
    assert!(on_battlefield(&engine, lk::P1, index::CRAW_WURM).is_some());
    assert!(!keywords(&engine, wurm).contains(KeywordSet::HASTE));
}

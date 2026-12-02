//! `cards/creatures/promo_w1a/kjeldoran_royal_guard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kjeldoran_royal_guard() -> CardIndex {
    card_index("8137e765-4df9-469f-a527-dee91d58fb7e")
}

/// Kjeldoran Royal Guard ({3}{W}{W} 2/5 Human Soldier):
/// "{T}: All combat damage that would be dealt to you by unblocked creatures
/// this turn is dealt to this creature instead."
#[test]
fn kjeldoran_royal_guard_redirects_unblocked_combat_damage_but_not_spell_damage() {
    let mut e = lk::game(
        SEED,
        &[kjeldoran_royal_guard()],
        &[grizzly_bears(), gray_ogre()],
        &[],
        &[lightning_bolt()],
    );
    let guard = lk::obj(&e, lk::P0, kjeldoran_royal_guard());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let ogre = lk::obj(&e, lk::P1, gray_ogre());

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[bears, ogre]);
    lk::block(&mut e, &[]);

    // After declare blockers, P1 passes priority to P0; P0 taps the Guard.
    lk::pass_once(&mut e);
    lk::use_ability(&mut e, lk::P0, kjeldoran_royal_guard(), 0, &[], &[]);
    assert!(lk::tapped(&e, guard));

    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "all combat damage from both unblocked creatures was redirected"
    );
    assert_eq!(
        lk::damage_on(&e, guard),
        4,
        "Kjeldoran Royal Guard took 2 + 2 redirected combat damage"
    );

    // Noncombat damage from a spell still hits P0, not the Guard.
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[], &[lk::P0]);
    assert_eq!(lk::life(&e, lk::P0), 17);
    assert_eq!(lk::damage_on(&e, guard), 4);
}

//! `cards/creatures/promo_w2a/gustcloak_savior.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gustcloak_savior() -> CardIndex {
    card_index("3d5205ad-6fd0-4afc-b817-c86b6bddb325")
}

/// Gustcloak Savior ({4}{W} 3/4 Flying Bird Soldier):
/// "Whenever a creature you control becomes blocked, you may untap that creature
/// and remove it from combat."
#[test]
fn gustcloak_savior_untaps_and_removes_blocked_attacker_when_accepted() {
    let mut e = lk::game(
        SEED,
        &[gustcloak_savior(), grizzly_bears()],
        &[craw_wurm()],
        &[],
        &[],
    );
    let savior = lk::obj(&e, lk::P0, gustcloak_savior());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let wurm = lk::obj(&e, lk::P1, craw_wurm());
    assert!(keywords(&e, savior).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[bear]);
    assert!(lk::tapped(&e, bear));
    lk::block(&mut e, &[(wurm, bear)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
    assert!(!lk::tapped(&e, bear), "blocked attacker was untapped");
    assert_eq!(lk::damage_on(&e, bear), 0, "removed from combat cleanly");
    assert_eq!(lk::damage_on(&e, wurm), 0, "dealt no combat damage");
}

#[test]
fn gustcloak_savior_declining_trigger_leaves_attacker_in_combat() {
    let mut e = lk::game(
        SEED,
        &[gustcloak_savior(), grizzly_bears()],
        &[craw_wurm()],
        &[],
        &[],
    );
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let wurm = lk::obj(&e, lk::P1, craw_wurm());

    let _ = lk::attack(&mut e, &[bear]);
    lk::block(&mut e, &[(wurm, bear)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);
    assert_eq!(lk::damage_on(&e, wurm), 2);
}

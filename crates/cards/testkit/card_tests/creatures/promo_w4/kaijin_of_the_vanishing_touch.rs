//! `cards/creatures/promo_w4/kaijin_of_the_vanishing_touch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kaijin_of_the_vanishing_touch() -> CardIndex {
    card_index("cd8bab2c-b04f-43a2-9786-df5f7411bf16")
}

/// Kaijin of the Vanishing Touch ({1}{U} 0/3 Defender Spirit):
/// "Defender"
/// "Whenever this creature blocks a creature, return that creature to its
/// owner's hand at end of combat."
#[test]
fn kaijin_has_defender_and_bounces_blocked_attacker_at_end_of_combat() {
    let mut e = lk::game(
        SEED,
        &[kaijin_of_the_vanishing_touch()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let kaijin = lk::obj(&e, lk::P0, kaijin_of_the_vanishing_touch());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, kaijin), (0, 3));
    assert!(keywords(&e, kaijin).contains(KeywordSet::DEFENDER));

    // Defender: cannot attack on P0's turn, so pass to P1's turn.
    reach_their_main_phase(&mut e, lk::P1);
    let _offer = lk::attack(&mut e, &[opp_bear]);
    lk::block(&mut e, &[(kaijin, opp_bear)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, kaijin), Zone::Battlefield);
    assert_eq!(
        lk::zone_of(&e, opp_bear),
        Zone::Hand,
        "blocked attacker returned to owner's hand at end of combat"
    );
}

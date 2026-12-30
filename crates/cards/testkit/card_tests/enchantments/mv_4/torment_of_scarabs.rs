//! An upkeep trigger has a player even without a target.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

#[test]
fn torment_of_scarabs_charges_the_enchanted_player() {
    let curse = card_index("4ba5bcee-fc95-4d05-965e-b1762529ec5f");
    for (revision, loss) in [(8, 0), (RULES_REVISION, 3)] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[curse], &[]);
        let before = lk::life(&e, lk::P1);
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
        lk::cast_until_asked(&mut e, lk::P0, curse);
        match e.pending() {
            Pending::ChoosePlayer { .. } => lk::aim_player(&mut e, lk::P1),
            _ => lk::aim(&mut e, &[], &[lk::P1]),
        }
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, lk::P1), 0);
        lk::next_main(&mut e, lk::P1);
        assert_eq!(lk::life(&e, lk::P1), before - loss);
    }
}

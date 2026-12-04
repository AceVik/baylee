//! Warrior en-Kor, played.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn warrior_en_kor_can_attack_when_it_has_a_legal_recipient_for_redirection() {
    let subject = card_index("1245b165-e26f-4839-8468-2e95148fc6f6");
    let mut e = lk::game(SEED, &[subject], &[], &[], &[]);
    let body = lk::obj(&e, lk::P0, subject);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected")
    };
    assert!(legal.abilities.contains(&(body, 0)));
    lk::attackers_offered(&mut e);
    lk::declare(&mut e, &[body]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);
}

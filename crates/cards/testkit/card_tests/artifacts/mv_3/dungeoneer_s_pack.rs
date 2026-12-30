use super::*;
use baylee_core::preset::RULES_REVISION;
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_pack_opens_only_as_a_sorcery() {
    let card = card_index("c66976d3-57f1-4c48-ada0-d74081f1699a");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        assert!(lk::offered(&e, card, P0, 0));
        reach_their_main_phase(&mut e, P1);
        lk::pass_once(&mut e);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        assert_eq!(lk::offered(&e, card, P0, 0), revision < 9);
    }
}

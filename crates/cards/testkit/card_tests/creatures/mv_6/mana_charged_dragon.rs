#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_attack_counts_mana_from_both_players() {
    for revision in [8, RULES_REVISION] {
        let card = index::MANA_CHARGED_DRAGON;
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let dragon = lk::obj(&e, P0, card);
        assert!(lk::attackers_offered(&mut e).contains(&dragon));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(dragon, Defender::Player(P1))],
            },
        )
        .unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        lk::float(&mut e, P1, &[(ManaColor::Blue, 1)]);
        for (seat, n) in [(P0, 2), (P1, 1)] {
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseNumber { .. })
            });
            e.apply(seat, PlayerAction::ChooseNumber(n)).unwrap();
            assert_eq!(lk::pool_total(&e, seat), 0);
        }
        lk::settle(&mut e);
        assert_eq!(
            power_of(&e, dragon),
            Some(if revision >= 9 { 8 } else { 5 })
        );
    }
}

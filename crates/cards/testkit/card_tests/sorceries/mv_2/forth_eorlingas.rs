#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn two_players_damaged_in_one_step_make_one_trigger() {
    use baylee_engine::zone::ZoneLocation;
    let card = index::FORTH_EORLINGAS;
    let p2 = PlayerId::new(2);
    for revision in [8, RULES_REVISION] {
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(revision)
            .hand(0, &[card])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        lk::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::White, 1)]);
        lk::announce(&mut e, P0, card, 0, 2, &[], &[]);
        lk::settle(&mut e);
        let tokens = tokens_of(&e, P0);
        assert_eq!(tokens.len(), 2);
        lk::attackers_offered(&mut e);
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (tokens[0], Defender::Player(P1)),
                    (tokens[1], Defender::Player(p2)),
                ],
            },
        )
        .unwrap();
        for _ in 0..50 {
            match e.pending().clone() {
                Pending::Priority { .. } if !stack_is_empty(&e) => break,
                Pending::Priority { .. } => lk::pass_once(&mut e),
                Pending::ChooseBlockers { .. } => lk::block(&mut e, &[]),
                Pending::Arrange { cards, .. } if revision < 9 && cards.len() == 2 => break,
                p => panic!("unexpected in combat: {p:?}"),
            }
        }
        assert_eq!(lk::life(&e, P1), 18);
        assert_eq!(lk::life(&e, p2), 18);
        if !matches!(e.pending(), Pending::Arrange { .. }) {
            assert_eq!(
                e.state().zones.list(ZoneLocation::Stack).len(),
                if revision >= 9 { 1 } else { 2 }
            );
        }
    }
}

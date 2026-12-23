//! Goblin Traprunner, played: three coins, and each won one is another attacking Goblin.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fbdffef0-9119-4650-9f92-58e8a664db6f")
}

#[test]
fn each_won_flip_is_an_attacking_goblin() {
    let mut seen = [false; 4];
    for seed in 0..60 {
        let mut e = kit::game_now(seed, &[card()], &[], &[], &[]);
        let runner = kit::obj(&e, P0, card());
        kit::attackers_offered(&mut e);
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(runner, Defender::Player(P1))],
            },
        )
        .unwrap();
        kit::settle(&mut e);
        let flips: Vec<bool> = e
            .journal()
            .entries()
            .iter()
            .filter_map(|entry| match entry.event {
                baylee_engine::event::GameEvent::CoinFlipped { won, .. } => Some(won),
                _ => None,
            })
            .collect();
        assert_eq!(flips.len(), 3);
        let wins = flips.iter().filter(|won| **won).count();
        let goblins = tokens_of(&e, P0);
        assert_eq!(goblins.len(), wins);
        assert!(
            goblins
                .iter()
                .all(|&g| kit::tapped(&e, g) && pt(&e, g) == (1, 1))
        );
        kit::through_combat(&mut e);
        assert_eq!(
            kit::life(&e, P1),
            20 - 4 - i32::try_from(wins).unwrap(),
            "they attack"
        );
        seen[wins] = true;
    }
    assert!(seen[1] && seen[2], "the coins fell both ways");
}

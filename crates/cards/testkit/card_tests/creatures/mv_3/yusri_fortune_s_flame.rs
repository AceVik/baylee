//! Yusri, Fortune's Flame, played: cards for won coins, damage for lost ones, a free hand for five.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2c0a0a7d-b12f-47c8-a6a6-d046f999ec6b")
}

/// Attacks, chooses `coins`, and returns the number of won flips with the table.
fn gamble(seed: u64, coins: u32) -> (u32, Engine<RegistryLookup>) {
    let mut e = kit::game_now(seed, &[card()], &[], &[lightning_bolt()], &[]);
    let yusri = kit::obj(&e, P0, card());
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(yusri, Defender::Player(P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (P0, 1, 5));
    e.apply(P0, PlayerAction::ChooseNumber(coins)).unwrap();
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
    assert_eq!(flips.len(), usize::try_from(coins).unwrap());
    let wins = u32::try_from(flips.iter().filter(|won| **won).count()).unwrap();
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        1 + usize::try_from(wins).unwrap()
    );
    assert_eq!(
        kit::life(&e, P0),
        20 - 2 * i32::try_from(coins - wins).unwrap()
    );
    (wins, e)
}

#[test]
fn five_won_flips_make_your_spells_free_this_turn() {
    let (mut five, mut fewer) = (false, false);
    for seed in 0..600 {
        let (wins, mut e) = gamble(seed, 5);
        assert_eq!(
            kit::castable(&e, P0, lightning_bolt()),
            wins == 5,
            "no mana is there"
        );
        if wins == 5 {
            kit::cast_at(&mut e, P0, lightning_bolt(), &[], &[P1]);
            assert_eq!(kit::life(&e, P1), 17);
            five = true;
        } else {
            fewer = true;
        }
        if five && fewer {
            return;
        }
    }
    panic!("five wins never came up");
}

#[test]
fn winning_every_flip_of_fewer_coins_frees_nothing() {
    for seed in 0..60 {
        let (wins, e) = gamble(seed, 1);
        assert!(!kit::castable(&e, P0, lightning_bolt()));
        if wins == 1 {
            return;
        }
    }
    panic!("one coin was never won");
}

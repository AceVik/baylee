//! `cards/creatures/promo_w2a/crazed_firecat.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn crazed_firecat() -> CardIndex {
    card_index("ba7cc6be-e575-4592-ada7-bbad3ae2225b")
}

/// Crazed Firecat ({5}{R}{R} 4/4 Elemental Cat):
/// "When this creature enters, flip a coin until you lose a flip. Put a +1/+1
/// counter on this creature for each flip you won."
#[test]
fn crazed_firecat_flips_until_loss_and_gains_counters_equal_to_wins() {
    let mut saw_zero = false;
    let mut saw_wins = false;

    for seed in 0..32 {
        let mut e = lk::game(seed, &[], &[], &[crazed_firecat()], &[]);
        let journal_from = e.state().journal.len();

        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 7)]);
        cast_with_floating(&mut e, lk::P0, crazed_firecat());
        lk::settle(&mut e);

        let flips: Vec<bool> = e.state().journal.entries()[journal_from..]
            .iter()
            .filter_map(|entry| match entry.event {
                GameEvent::CoinFlipped { won, .. } => Some(won),
                _ => None,
            })
            .collect();
        assert!(!flips.is_empty(), "ETB must flip at least once");
        assert_eq!(flips.last(), Some(&false), "stops on first lost flip");
        assert!(
            flips[..flips.len() - 1].iter().all(|&won| won),
            "every flip before the final loss was won"
        );

        let wins = flips.len() - 1;
        saw_zero |= wins == 0;
        saw_wins |= wins > 0;

        let cat = lk::obj(&e, lk::P0, crazed_firecat());
        assert_eq!(
            counters_on(&e, cat, CounterKind::P1P1),
            u16::try_from(wins).unwrap(),
            "one +1/+1 counter per won flip"
        );
        let bonus = i16::try_from(wins).unwrap();
        assert_eq!(pt(&e, cat), (4 + bonus, 4 + bonus));
    }

    assert!(saw_zero, "exercised an immediate loss (0 counters)");
    assert!(saw_wins, "exercised winning at least one flip");
}

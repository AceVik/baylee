//! Goblin Archaeologist — {1}{R} — Creature — Goblin Artificer (1/2)
//! "{R}, {T}: Flip a coin. If you win the flip, destroy target artifact and untap this
//! creature. If you lose the flip, sacrifice this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::GameEvent;

fn goblin_archaeologist() -> CardIndex {
    card_index("7d61dd63-7c39-4d43-ba8e-a4e1b98c2192")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

#[test]
fn goblin_archaeologist_win_destroys_artifact_and_untaps_loss_sacrifices_self() {
    let mut saw_win = false;
    let mut saw_loss = false;

    for seed in 0..48 {
        let mut e = lk::game(seed, &[goblin_archaeologist()], &[iron_myr()], &[], &[]);
        let gob = lk::obj(&e, lk::P0, goblin_archaeologist());
        let myr = lk::obj(&e, lk::P1, iron_myr());

        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        lk::use_ability(&mut e, lk::P0, goblin_archaeologist(), 0, &[myr], &[]);

        let won = e
            .state()
            .journal
            .entries()
            .iter()
            .rev()
            .find_map(|entry| match entry.event {
                GameEvent::CoinFlipped { won, .. } => Some(won),
                _ => None,
            })
            .expect("coin flip recorded");

        if won {
            saw_win = true;
            assert!(in_graveyard(&e, lk::P1, iron_myr()).is_some());
            assert!(on_battlefield(&e, lk::P0, goblin_archaeologist()).is_some());
            assert!(!lk::tapped(&e, gob));
        } else {
            saw_loss = true;
            assert!(in_graveyard(&e, lk::P0, goblin_archaeologist()).is_some());
            assert!(on_battlefield(&e, lk::P1, iron_myr()).is_some());
        }

        if saw_win && saw_loss {
            break;
        }
    }

    assert!(
        saw_win && saw_loss,
        "expected both coin outcomes across seeds"
    );
}

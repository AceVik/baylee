//! `cards/creatures/promo_w1a/ingenious_thief.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ingenious_thief() -> CardIndex {
    card_index("73ea2949-5812-478d-8f09-00743ce4d40f")
}

/// Ingenious Thief ({1}{U} 1/1 Human Rogue, Flying):
/// "When this creature enters, look at target player's hand."
#[test]
fn ingenious_thief_can_look_at_either_players_hand_on_entry() {
    for target in [lk::P1, lk::P0] {
        let mut e = lk::game(
            SEED,
            &[island(), island()],
            &[],
            &[ingenious_thief(), mountain()],
            &[forest(), sol_ring()],
        );
        cast_from_hand(&mut e, lk::P0, ingenious_thief());

        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets {
            player,
            player_options,
            ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!(player, lk::P0);
        assert!(
            player_options.contains(&lk::P0) && player_options.contains(&lk::P1),
            "\"target player\" offers both players: {player_options:?}"
        );
        let expected_hand = e.state().zones.list(ZoneLocation::Hand(target)).clone();
        lk::aim(&mut e, &[], &[target]);

        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: ChoicePrompt::LookAtHand,
                    ..
                }
            )
        });
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!(player, lk::P0);
        assert_eq!(options, expected_hand);
        assert_eq!((min, max), (0, 0));
        e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
        lk::settle(&mut e);

        let thief = lk::obj(&e, lk::P0, ingenious_thief());
        assert_eq!(pt(&e, thief), (1, 1));
        assert!(keywords(&e, thief).contains(KeywordSet::FLYING));
        assert_eq!(
            *e.state().zones.list(ZoneLocation::Hand(target)),
            expected_hand
        );
    }
}

//! `cards/2021-q3/src/mid/sigarda_champion_of_light.rs`, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

fn sigarda() -> CardIndex {
    card_index("24919141-82d2-42ad-963c-e53511a868b3")
}

/// Attacks with Sigarda beside `others`, a Human on top of the library, and
/// answers with the five cards on top as the attack found them, top card last.
#[track_caller]
fn sigarda_attacks(revision: u16, others: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut board = vec![sigarda()];
    board.extend_from_slice(others);
    let mut e = lk::game_at(revision, SEED, &board, &[], &[index::ELITE_VANGUARD], &[]);
    lk::put_on_top(&mut e, P0, index::ELITE_VANGUARD);
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    let looked_at = library[library.len() - 5..].to_vec();
    let angel = lk::obj(&e, P0, sigarda());
    assert!(lk::attackers_offered(&mut e).contains(&angel));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(angel, Defender::Player(P1))],
        },
    )
    .unwrap();
    (e, looked_at)
}

/// "Whenever Sigarda attacks, if you control three or more creatures with
/// different powers, look at the top five cards of your library. You may reveal
/// a Human creature card from among them and put it into your hand. Put the rest
/// on the bottom of your library **in a random order**."
///
/// Below rules revision 6 the player chose the order.
#[test]
fn the_rest_goes_to_the_bottom_in_a_random_order_nobody_chooses() {
    let powers = [index::GRIZZLY_BEARS, index::LLANOWAR_ELVES];
    let take_the_human = |revision: u16| {
        let (mut e, looked_at) = sigarda_attacks(revision, &powers);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
            unreachable!()
        };
        let human = looked_at[4];
        assert_eq!(options, [human], "the only Human creature card of the five");
        assert_eq!(min, 0, "\"you may reveal\"");
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![human],
            },
        )
        .unwrap();
        (e, looked_at)
    };

    let (e, looked_at) = take_the_human(6);
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "nobody is asked for an order: {:?}",
        e.pending()
    );
    assert!(in_hand(&e, P0, index::ELITE_VANGUARD).is_some());
    let bottom = e.state().zones.list(ZoneLocation::Library(P0))[..4].to_vec();
    for card in &looked_at[..4] {
        assert!(bottom.contains(card), "{card:?} is on the bottom");
    }

    let (e, _) = take_the_human(5);
    assert!(
        matches!(e.pending(), Pending::Arrange { player: P0, .. }),
        "a recorded game keeps its question: {:?}",
        e.pending()
    );
}

/// Two powers among three creatures are not three different powers.
#[test]
fn coven_counts_different_powers() {
    let (mut e, looked_at) =
        sigarda_attacks(6, &[index::GRIZZLY_BEARS, index::GRIZZLY_BEARS]);
    lk::through_combat(&mut e);
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    assert_eq!(library[library.len() - 5..], looked_at[..], "nothing was looked at");
}

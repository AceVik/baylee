//! Rose Room Treasurer, played: two Treasures a turn, and from the third creature on {X}
//! for X damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{answer, tokens};
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d73f02e0-53fa-4437-ab3a-89a9a1db27c5")
}

fn bear(e: &mut Engine<RegistryLookup>) {
    kit::float(e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(e, P0, index::GRIZZLY_BEARS);
}

/// Two creatures have come this turn, and a third one's trigger asks its question.
fn third_time() -> Engine<RegistryLookup> {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre()],
        &[index::GRIZZLY_BEARS; 3],
        &[],
    );
    for n in 1..=2 {
        bear(&mut e);
        kit::settle(&mut e);
        assert_eq!(tokens(&e, P0).len(), n, "a Treasure and no question");
    }
    bear(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    kit::until_asked(&mut e);
    e
}

#[test]
fn the_third_time_x_mana_is_x_damage_at_a_target_chosen_after_paying() {
    let mut e = third_time();
    answer(&mut e, P0, true);
    let Pending::ChooseNumber { player, max, .. } = e.pending().clone() else {
        panic!("how much: {:?}", e.pending());
    };
    assert_eq!(player, P0);
    assert!(max >= 4, "the floating mana at least: {max}");
    e.apply(P0, PlayerAction::ChooseNumber(3)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(
        kit::pool_total(&e, P0),
        1,
        "paid before the target is chosen"
    );
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(tokens(&e, P0).len(), 2, "no third Treasure");
}

#[test]
fn declined_it_does_nothing() {
    let mut e = third_time();
    answer(&mut e, P0, false);
    kit::settle(&mut e);
    assert_eq!(kit::pool_total(&e, P0), 4);
    assert_eq!(kit::life(&e, P1), 20);
}

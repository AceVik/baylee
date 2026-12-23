//! Fell Beast's Shriek: they choose, it is tapped and goaded.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d660f6a0-3642-4445-b877-fda2a2950680")
}

/// The opponent has a Bear and an Angel and gives up the Bear; both, with the
/// Shriek on its way.
#[track_caller]
fn they_choose_the_bear(e: &mut Engine<RegistryLookup>) {
    let (bears, angel) = (
        kit::obj(e, P1, index::GRIZZLY_BEARS),
        kit::obj(e, P1, index::SERRA_ANGEL),
    );
    let (asked, options) = kit::card_choice(e);
    assert_eq!(asked, P1);
    assert!(options.contains(&bears) && options.contains(&angel));
    kit::choose(e, &[bears]);
    kit::settle(e);
    assert!(kit::tapped(e, bears) && !kit::tapped(e, angel));

    pass_until(
        e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    assert!(
        e.apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "the goaded Bear attacks if able"
    );
    let attackers = vec![(bears, Defender::Player(P0))];
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .expect("the Angel is free to stay");
}

fn theirs() -> [CardIndex; 2] {
    [index::GRIZZLY_BEARS, index::SERRA_ANGEL]
}

/// "Each opponent chooses a creature they control. Tap and goad the chosen
/// creatures."
#[test]
fn the_chosen_creature_is_tapped_and_goaded() {
    let mut e = kit::game_now(SEED, &[], &theirs(), &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    they_choose_the_bear(&mut e);
}

/// "Splice onto instant or sorcery {2}{U}{R}"
#[test]
fn spliced_it_does_the_same_and_stays_in_hand() {
    let reach = index::REACH_THROUGH_MISTS;
    let mut e = kit::game_now(SEED, &[], &theirs(), &[reach, card()], &[]);
    let shriek = in_hand(&e, P0, card()).unwrap();
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Blue, 2),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 2),
        ],
    );
    cast_with_floating(&mut e, P0, reach);
    kit::choose(&mut e, &[shriek]);
    assert_eq!(kit::pool_total(&e, P0), 0);
    they_choose_the_bear(&mut e);
    assert_eq!(kit::zone_of(&e, shriek), Zone::Hand);
}

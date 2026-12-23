//! Hellkite Courser: the commander rides along for a turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c5abd58f-3e00-447b-a978-64cb88ad501b")
}

/// "You may put a commander you own from the command zone onto the
/// battlefield. It gains haste. Return it to the command zone at the beginning
/// of the next end step."
#[test]
fn the_commander_attacks_at_once_and_goes_home_at_the_end_step() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ogre], &[ogre]);
    let commander = kit::in_command_zone(&mut e, P0, ogre);
    kit::in_command_zone(&mut e, P1, ogre);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, P0, card());
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!((player, offered), (P0, vec![commander]), "only your own");
    kit::choose(&mut e, &[commander]);
    kit::settle(&mut e);
    kit::attack(&mut e, &[commander]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    kit::to_step(&mut e, P0, baylee_engine::turn::Step::End);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, commander), Zone::Command);
    assert!(on_battlefield(&e, P0, card()).is_some());
}

/// A commander that has left the battlefield before the end step is another
/// object there (CR 400.7) and is not fetched from where it went.
#[test]
fn a_commander_that_died_is_not_sent_home_from_the_graveyard() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ogre], &[]);
    let commander = kit::in_command_zone(&mut e, P0, ogre);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, P0, card());
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[commander]);
    kit::settle(&mut e);
    bury(&mut e, &[commander]);
    e.refresh_offer();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    // "Your commander may go to the command zone": no, let it lie there.
    kit::yes_no(&mut e, false);
    kit::next_main(&mut e, P1);
    assert_eq!(kit::zone_of(&e, commander), Zone::Graveyard);
}

//! Awaken the Sleeper — {3}{R} — Sorcery
//! A creature for a turn, and its Equipment for good.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d4df1710-7402-45a7-966f-b51ddc087fbe")
}

const MANA: [(ManaColor, u32); 2] = [(ManaColor::Red, 1), (ManaColor::Colorless, 3)];

/// "Gain control of target creature until end of turn. Untap that creature. It
/// gains haste until end of turn." Theirs attacks them and goes home.
#[test]
fn a_borrowed_creature_attacks_at_once_and_goes_back() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[bears], &[card()], &[]);
    let (theirs, before) = (kit::obj(&e, P1, bears), kit::life(&e, P1));
    kit::float(&mut e, P0, &MANA);
    kit::cast_at(&mut e, P0, card(), &[theirs], &[]);
    assert_eq!(e.state().object(theirs).unwrap().controller, P0);
    kit::attack(&mut e, &[theirs]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), before - 2);
    kit::next_main(&mut e, P1);
    assert_eq!(e.state().object(theirs).unwrap().controller, P1);
}

/// "If it's equipped, you may destroy all Equipment attached to that
/// creature." The creature itself stays, and so does a declined Equipment.
#[test]
fn its_equipment_is_destroyed_if_you_wish() {
    let (bears, splitter) = (index::GRIZZLY_BEARS, index::BONESPLITTER);
    for destroy in [true, false] {
        let board = [bears, splitter];
        let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
        let [wearer, blade] = board.map(|c| kit::obj(&e, P0, c));
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        kit::use_ability(&mut e, P0, splitter, 0, &[wearer], &[]);
        assert_eq!(pt(&e, wearer), (4, 2));
        kit::float(&mut e, P0, &MANA);
        cast_with_floating(&mut e, P0, card());
        kit::aim(&mut e, &[wearer], &[]);
        assert_eq!(kit::until_asked(&mut e), P0);
        kit::yes_no(&mut e, destroy);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, wearer), Zone::Battlefield);
        let blade_is = if destroy {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(kit::zone_of(&e, blade), blade_is);
    }
}

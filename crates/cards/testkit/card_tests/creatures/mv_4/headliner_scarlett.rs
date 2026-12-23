//! Headliner Scarlett: nobody blocks on her first turn, and each upkeep
//! brings a card only she sees.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f5420901-b5e6-4d54-b3e8-5f45e37f1fab")
}

/// "When Headliner Scarlett enters, creatures target player controls can't
/// block this turn."
#[test]
fn the_chosen_players_creatures_cannot_block_this_turn() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[ogre], &[ogre], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
        )
    });
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        kit::aim(&mut e, &[], &[P1]);
    } else {
        kit::aim_player(&mut e, P1);
    }
    kit::settle(&mut e);
    let attackers = [kit::obj(&e, P0, ogre), kit::obj(&e, P0, card())];
    kit::attack(&mut e, &attackers);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 2 - 3, "nobody could block");
}

/// "At the beginning of your upkeep, exile the top card of your library face
/// down. You may look at and play that card this turn." Her controller alone
/// sees it, and tomorrow it can't be played any more.
#[test]
fn the_card_is_seen_and_played_by_her_controller_this_turn_only() {
    for plays in [true, false] {
        let bolt = index::LIGHTNING_BOLT;
        let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
        let hidden = kit::put_on_top(&mut e, P0, bolt);
        kit::next_main(&mut e, P0);
        let object = e.state().object(hidden).unwrap();
        assert_eq!(object.zone, Zone::Exile);
        assert!(
            object
                .status
                .contains(baylee_engine::object::Status::FACE_DOWN)
        );
        assert_eq!([P0, P1].map(|p| object.may_look_at_exile(p)), [true, false]);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        assert!(kit::playable(&e, P0, hidden));
        if plays {
            kit::cast_from(&mut e, P0, hidden, &[], &[P1]);
            assert_eq!(kit::life(&e, P1), 17);
            continue;
        }
        kit::next_main(&mut e, P0);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        assert!(!kit::playable(&e, P0, hidden), "that was the turn before");
        assert_eq!(kit::zone_of(&e, hidden), Zone::Exile);
    }
}

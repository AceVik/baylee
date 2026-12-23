//! Helm of Obedience: it mills to a creature or to X, and trades itself for
//! the creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("16cadebf-c484-41f8-9e38-5c2c528f5b54")
}

/// Activates the Helm for `x` against player 1 and lets it resolve.
#[track_caller]
fn command(e: &mut Engine<RegistryLookup>, x: u32, pick: &[ObjectId]) {
    kit::float(e, P0, &[(ManaColor::Colorless, x)]);
    activate(e, P0, card(), 0);
    for _ in 0..3 {
        match e.pending().clone() {
            Pending::ChooseNumber { player, min, .. } => {
                assert_eq!(min, 1, "X can't be 0");
                e.apply(player, PlayerAction::ChooseNumber(x)).unwrap();
            }
            Pending::ChooseTargets { .. } => kit::aim(e, &[], &[P1]),
            Pending::ChoosePlayer { .. } => kit::aim_player(e, P1),
            _ => break,
        }
    }
    kit::resolve_with(e, pick);
}

/// "… until a creature card or X cards have been put into their graveyard this
/// way, whichever comes first. If one or more creature cards were put into
/// that graveyard this way, sacrifice this artifact and put one of them onto
/// the battlefield under your control."
#[test]
fn it_stops_at_the_creature_or_at_x() {
    let ogre = index::GRAY_OGRE;
    for (x, creature) in [(5, true), (2, false)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[ogre]);
        let helm = kit::obj(&e, P0, card());
        // Third from the top: two Forests lie above it.
        let ogre = in_hand(&e, P1, ogre).unwrap();
        let state = e.dev_state_mut(P1).unwrap();
        let at = state.zones.list(ZoneLocation::Library(P1)).len() - 2;
        state
            .move_object(
                ogre,
                ZoneLocation::Library(P1),
                baylee_engine::zone::ZonePosition::Index(at),
                baylee_engine::event::Cause::Setup,
            )
            .unwrap();
        e.refresh_offer();
        assert_eq!(kit::top_of(&e, P1, 3)[2], ogre);
        command(&mut e, x, &[ogre]);
        assert_eq!(e.state().zones.list(ZoneLocation::Graveyard(P1)).len(), 2);
        let (theirs, own) = if creature {
            (Zone::Battlefield, Zone::Graveyard)
        } else {
            (Zone::Library, Zone::Battlefield)
        };
        assert_eq!(
            (kit::zone_of(&e, ogre), kit::zone_of(&e, helm)),
            (theirs, own)
        );
        if creature {
            assert_eq!(e.state().object(ogre).unwrap().controller, P0);
        }
    }
}

/// Where cards can't reach the graveyard the process never stops: the whole
/// library is exiled, even for an X of 1.
#[test]
fn with_no_graveyard_the_library_goes() {
    let ogre = index::GRAY_OGRE;
    let rest = index::REST_IN_PEACE;
    let mut e = kit::game_now(SEED, &[card(), rest], &[], &[], &[ogre]);
    let helm = kit::obj(&e, P0, card());
    let ogre = kit::put_on_top(&mut e, P1, ogre);
    command(&mut e, 1, &[ogre]);
    assert!(e.state().zones.list(ZoneLocation::Library(P1)).is_empty());
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(kit::zone_of(&e, helm), Zone::Battlefield);
}

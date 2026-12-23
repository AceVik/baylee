//! Hela, Mistress of Darkness: Zombies for lost life, and a tutor in death.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_engine::event::GameEvent;
use kit::{P0, P1};

const HELA: CardIndex = index::HELA_MISTRESS_OF_DARKNESS;
const BOLT: CardIndex = index::LIGHTNING_BOLT;

/// The Zombies of `P0`, every one of which has to be a tapped 2/2.
fn zombies(e: &Engine<RegistryLookup>) -> usize {
    let mut n = 0;
    for &id in e.state().zones.list(ZoneLocation::Battlefield) {
        let it = e.state().object(id).unwrap();
        if it.controller == P0 && it.card.is_none() {
            let c = it.characteristics();
            assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
            assert_eq!(c.colors, ColorSet::of(Color::Black));
            assert!(kit::tapped(e, id), "it entered tapped");
            n += 1;
        }
    }
    n
}

/// `seat` bolts `at`. Returns who is asked for the Zombies, if anybody.
fn bolt(e: &mut Engine<RegistryLookup>, seat: PlayerId, at: PlayerId) -> Option<PlayerId> {
    kit::float(e, seat, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, seat, BOLT);
    kit::aim(e, &[], &[at]);
    pass_until(e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
    });
    match e.pending() {
        Pending::YesNo { player, .. } => Some(*player),
        _ => None,
    }
}

/// "Whenever a player loses life during your turn, you may create that many
/// tapped 2/2 black Zombie creature tokens. Do this only once each turn.":
/// either player's life, a no keeps the one time, a yes uses it up.
#[test]
fn a_zombie_for_each_life_lost_once_each_turn() {
    let mut e = kit::game_now(SEED, &[HELA], &[], &[BOLT; 4], &[BOLT]);
    assert_eq!(bolt(&mut e, P0, P1), Some(P0), "it is mine to decide");
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(zombies(&e), 0);
    assert_eq!(bolt(&mut e, P0, P0), Some(P0), "my own life counts too");
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(zombies(&e), 3, "that many");
    assert_eq!(bolt(&mut e, P0, P1), None, "once each turn");
    assert_eq!(zombies(&e), 3);
    // Theirs is not my turn.
    kit::next_main(&mut e, P1);
    assert_eq!(bolt(&mut e, P1, P0), None);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (14, 14));
}

/// All of a combat's damage is one loss of life (CR 510.2).
#[test]
fn an_attack_is_one_loss_of_all_its_damage() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[HELA, bears], &[], &[], &[]);
    let attackers = [HELA, bears].map(|card| kit::obj(&e, P0, card));
    kit::attackers_offered(&mut e);
    let attackers = attackers.map(|id| (id, Defender::Player(P1))).to_vec();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!((kit::life(&e, P1), zombies(&e)), (12, 8));
}

/// "(Cast only from your graveyard. Then exile it.) Search your library for a
/// card, put it into your hand or graveyard, then shuffle. You lose 3 life."
#[test]
fn the_tutor_waits_in_the_graveyard() {
    for to_hand in [true, false] {
        let mut e = kit::game_now(SEED, &[HELA], &[], &[HELA, index::SHOCK], &[]);
        let wanted = kit::put_on_top(&mut e, P0, index::SHOCK);
        kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        assert!(!kit::castable(&e, P0, HELA), "not out of the hand");
        let tutor = kit::into_graveyard(&mut e, P0, HELA);
        e.apply(P0, PlayerAction::CastSpell { card: tutor })
            .expect("it is cast from the graveyard");
        let (player, options) = kit::card_choice(&mut e);
        assert_eq!(player, P0);
        assert!(options.contains(&wanted) && options.len() > 1);
        // "a card" is there to be found (CR 701.23b).
        let nothing = PlayerAction::ChooseObjects { objects: vec![] };
        assert!(e.apply(P0, nothing).is_err());
        kit::choose(&mut e, &[wanted]);
        assert_eq!(kit::zone_of(&e, wanted), Zone::Library, "still to be put");
        let (_, options) = kit::card_choice(&mut e);
        assert_eq!(options, [wanted]);
        kit::choose(&mut e, if to_hand { &options } else { &[] });
        // The other Hela sees the life lost to the spell.
        assert_eq!(kit::until_asked(&mut e), P0);
        kit::yes_no(&mut e, true);
        kit::settle(&mut e);
        let there = [Zone::Graveyard, Zone::Hand][usize::from(to_hand)];
        assert_eq!(kit::zone_of(&e, wanted), there);
        assert_eq!(kit::zone_of(&e, tutor), Zone::Exile);
        assert_eq!((kit::life(&e, P0), zombies(&e)), (17, 3));
        // Nobody is shown the card: the spell does not say so.
        let mut events = e.state().journal.entries().iter();
        assert!(!events.any(|it| matches!(it.event, GameEvent::Revealed { .. })));
    }
}

/// With no card left nothing is found and nothing asked, and the 3 life are
/// lost all the same.
#[test]
fn an_empty_library_still_costs_the_life() {
    let mut e = kit::game_now(SEED, &[], &[], &[HELA], &[]);
    let tutor = kit::into_graveyard(&mut e, P0, HELA);
    let library = e.state().zones.list(ZoneLocation::Library(P0)).to_vec();
    for card in library {
        let to = ZoneLocation::Exile(P0);
        let (top, setup) = (
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        );
        let state = e.dev_state_mut(P0).unwrap();
        state.move_object(card, to, top, setup).unwrap();
    }
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    e.apply(P0, PlayerAction::CastSpell { card: tutor })
        .unwrap();
    pass_until(&mut e, |e| {
        assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
        stack_is_empty(e)
    });
    assert_eq!(kit::zone_of(&e, tutor), Zone::Exile);
    assert_eq!(kit::life(&e, P0), 17);
}

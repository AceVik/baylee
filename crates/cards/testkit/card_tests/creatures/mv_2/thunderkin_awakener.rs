//! Thunderkin Awakener: an Elemental frailer than itself burns once more.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c0171343-9c0f-4001-8f4e-a5af9256c4d2")
}

/// The Awakener attacks beside four dead creatures, with `extra` +1/+1
/// counters on it: Lightning Elemental (4/1) and Flamekin Brawler (0/2) are
/// Elementals, as Air Elemental (4/4) is, and Llanowar Elves (1/1) are not.
/// Answers what the trigger offers.
fn awakening(extra: u16) -> (Engine<RegistryLookup>, [ObjectId; 2], Vec<ObjectId>) {
    let dead = [
        index::LIGHTNING_ELEMENTAL,
        index::FLAMEKIN_BRAWLER,
        index::AIR_ELEMENTAL,
        index::LLANOWAR_ELVES,
    ];
    let mut e = kit::game_now(SEED, &[card()], &[], &dead, &[]);
    let [lightning, brawler, _, _] = dead.map(|card| kit::into_graveyard(&mut e, P0, card));
    let awakener = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, awakener, CounterKind::P1P1, extra);
    kit::attackers_offered(&mut e);
    let attackers = vec![(awakener, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let offered = aim_at(&mut e, P0, lightning);
    (e, [lightning, brawler], offered)
}

/// "Target Elemental creature card in your graveyard with toughness less than
/// this creature's toughness": two, and three with a counter.
#[test]
fn what_it_can_wake_follows_its_own_toughness() {
    let (_, [lightning, _], offered) = awakening(0);
    assert_eq!(offered, [lightning]);
    let (_, both, mut offered) = awakening(1);
    offered.sort();
    let mut both = both.to_vec();
    both.sort();
    assert_eq!(offered, both);
}

/// "Return that card to the battlefield tapped and attacking. Sacrifice it at
/// the beginning of the next end step."
#[test]
fn it_attacks_once_and_is_gone() {
    let (mut e, [lightning, _], _) = awakening(0);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, lightning), Zone::Battlefield);
    assert!(kit::tapped(&e, lightning));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 1 - 4);
    assert_eq!(kit::zone_of(&e, lightning), Zone::Battlefield);
    reach_their_main_phase(&mut e, P1);
    assert_eq!(kit::zone_of(&e, lightning), Zone::Graveyard);
}

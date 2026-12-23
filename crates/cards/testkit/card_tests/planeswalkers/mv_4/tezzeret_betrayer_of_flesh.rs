//! Tezzeret, Betrayer of Flesh: cheap artifacts, living artifacts, cards for tapping them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const TEZZERET: CardIndex = index::TEZZERET_BETRAYER_OF_FLESH;
const TOME: CardIndex = index::JAYEMDAE_TOME;
const COPTER: CardIndex = index::SMUGGLER_S_COPTER;
const STONE: CardIndex = index::MIND_STONE;

fn every(e: &Engine<RegistryLookup>, card: CardIndex) -> Vec<ObjectId> {
    let all = e.state().zones.list(ZoneLocation::Battlefield).to_vec();
    let is = |id: &ObjectId| {
        e.state()
            .object(*id)
            .unwrap()
            .card
            .is_some_and(|c| c.index == card)
    };
    all.into_iter().filter(is).collect()
}

fn with(board: &[CardIndex], hand: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let hand: Vec<CardIndex> = hand.iter().copied().chain([TEZZERET]).collect();
    let mut e = kit::game_now(SEED, board, &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, TEZZERET, &[], &[]);
    let walker = kit::obj(&e, P0, TEZZERET);
    (e, walker)
}

/// "The first activated ability of an artifact you activate each turn costs {2}
/// less to activate": a Tome reads for two once and for four after that.
#[test]
fn the_first_artifact_ability_is_cheaper() {
    let (mut e, _) = with(&[TOME, TOME], &[]);
    let tomes = every(&e, TOME);
    let before = kit::cards_in_hand(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    let read = |source| PlayerAction::ActivateAbility {
        source,
        ability_index: 0,
    };
    e.apply(P0, read(tomes[0])).unwrap();
    kit::settle(&mut e);
    assert_eq!(
        (kit::cards_in_hand(&e, P0), kit::pool_total(&e, P0)),
        (before + 1, 0)
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    assert!(!kit::offered(&e, TOME, P0, 0), "the second one costs four");
}

/// "Draw two cards. Then discard two cards unless you discard an artifact
/// card."
#[test]
fn an_artifact_pays_for_both_cards() {
    for artifact in [true, false] {
        let hand: &[CardIndex] = if artifact { &[STONE] } else { &[] };
        let (mut e, _) = with(&[], hand);
        let before = kit::cards_in_hand(&e, P0);
        activate(&mut e, P0, TEZZERET, 1);
        if artifact {
            let stone = in_hand(&e, P0, STONE).unwrap();
            kit::resolve_with(&mut e, &[stone]);
            assert_eq!(kit::zone_of(&e, stone), Zone::Graveyard);
            assert_eq!(kit::cards_in_hand(&e, P0), before + 1);
        } else {
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseCards { .. })
            });
            let (_, cards) = kit::card_choice(&mut e);
            kit::choose(&mut e, &cards[..2]);
            assert_eq!(kit::cards_in_hand(&e, P0), before);
        }
    }
}

/// "Target artifact becomes an artifact creature. If it isn't a Vehicle, it has
/// base power and toughness 4/4", for good.
#[test]
fn an_artifact_comes_alive_and_a_vehicle_keeps_its_size() {
    for (card, size) in [(STONE, (4, 4)), (COPTER, (3, 3))] {
        let (mut e, _) = with(&[card], &[]);
        let thing = kit::obj(&e, P0, card);
        kit::use_ability(&mut e, P0, TEZZERET, 2, &[thing], &[]);
        assert_eq!(pt(&e, thing), size);
        kit::next_main(&mut e, P1);
        let types = e.state().object(thing).unwrap().characteristics().types;
        assert!(
            types.contains(baylee_core::types::TypeSet::CREATURE)
                && types.contains(baylee_core::types::TypeSet::ARTIFACT)
        );
    }
}

/// "Whenever an artifact you control becomes tapped, draw a card."
#[test]
fn the_emblem_draws_for_a_tapped_artifact() {
    let (mut e, walker) = with(&[STONE], &[]);
    kit::set_counters(&mut e, walker, CounterKind::Loyalty, 6);
    kit::use_ability(&mut e, P0, TEZZERET, 3, &[], &[]);
    let before = kit::cards_in_hand(&e, P0);
    let stone = kit::obj(&e, P0, STONE);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: stone,
            ability_index: 0,
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), before + 1);
}

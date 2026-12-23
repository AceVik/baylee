//! Maarika: wants to be blocked, cannot be destroyed on your turn, and takes
//! a permanent from whoever's creature was dealt more than enough.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// 6/4, and a Wall of 0/8.
const WURM: CardIndex = index::CRAW_WURM;
const WALL: CardIndex = index::WALL_OF_STONE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const AXE: CardIndex = index::BONESPLITTER;
const RING: CardIndex = index::SOL_RING;
const BOLT: CardIndex = index::LIGHTNING_BOLT;

fn card() -> CardIndex {
    card_index("a46f9f5c-775c-470d-8935-9556e1bbb23d")
}

/// Maarika attacks and `blocker` blocks it.
#[track_caller]
fn fight(e: &mut Engine<RegistryLookup>, blocker: CardIndex) {
    let (maarika, blocker) = (kit::obj(e, P0, card()), kit::obj(e, P1, blocker));
    kit::attack(e, &[maarika]);
    kit::block(e, &[(blocker, maarika)]);
}

/// "Whenever Maarika deals damage to a creature, if that creature was dealt
/// excess damage this turn, that creature's controller sacrifices a
/// noncreature, nonland permanent": seat 1 chooses, among its artifacts.
#[test]
fn excess_damage_costs_the_controller_a_permanent() {
    let board = [WURM, BEARS, AXE, RING, forest()];
    let mut e = kit::game_now(SEED, &[card(), RING], &board, &[], &[]);
    let (axe, ring) = (kit::obj(&e, P1, AXE), kit::obj(&e, P1, RING));
    fight(&mut e, WURM);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        mut options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    options.sort_unstable();
    let mut wanted = vec![axe, ring];
    wanted.sort_unstable();
    assert_eq!((player, options, min, max), (P1, wanted, 1, 1));
    e.apply(
        P1,
        PlayerAction::ChooseObjects {
            objects: vec![ring],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, axe), Zone::Battlefield);
    kit::obj(&e, P0, card());
}

/// Seven on a toughness of eight is no excess, unless three were dealt
/// before.
#[test]
fn damage_dealt_before_counts_towards_the_excess() {
    for bolted in [false, true] {
        let mut e = kit::game_now(SEED, &[card()], &[WALL, AXE], &[BOLT], &[]);
        let (wall, axe) = (kit::obj(&e, P1, WALL), kit::obj(&e, P1, AXE));
        fight(&mut e, WALL);
        if bolted {
            pass_until(
                &mut e,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
            );
            kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
            kit::cast_at(&mut e, P0, BOLT, &[wall], &[]);
        }
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
                || e.state().turn.phase == Phase::SecondMain
        });
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            e.apply(P1, PlayerAction::ChooseObjects { objects: vec![axe] })
                .unwrap();
            kit::settle(&mut e);
        }
        let left = if bolted {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(
            (kit::zone_of(&e, wall), kit::zone_of(&e, axe)),
            (left, left),
            "bolted: {bolted}"
        );
    }
}

/// "As long as it's your turn, Maarika has indestructible": the Wurm's six
/// damage does not destroy it, and the opponent's turn takes the ability away.
#[test]
fn it_is_indestructible_on_your_turn_only() {
    let mut e = kit::game_now(SEED, &[card()], &[WURM], &[], &[]);
    let maarika = kit::obj(&e, P0, card());
    let safe = |e: &Engine<RegistryLookup>| {
        let object = e.state().object(maarika).expect("it is there");
        let keywords = object.characteristics().keywords;
        keywords.contains(KeywordSet::INDESTRUCTIBLE)
    };
    fight(&mut e, WURM);
    kit::through_combat(&mut e);
    assert_eq!(kit::damage_on(&e, maarika), 6);
    assert_eq!(kit::zone_of(&e, maarika), Zone::Battlefield);
    assert!(safe(&e));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(!safe(&e));
}

/// "Maarika, Brutal Gladiator must be blocked if able."
#[test]
fn a_creature_that_can_block_it_does() {
    let mut e = kit::game_now(SEED, &[card(), BEARS], &[WALL], &[], &[]);
    let (maarika, bears) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, BEARS));
    let wall = kit::obj(&e, P1, WALL);
    kit::must_be_blocked(&mut e, maarika, bears, wall);
}

//! Immard: charges up on one attack and lets go on the next.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const WURM: CardIndex = index::CRAW_WURM;

fn card() -> CardIndex {
    card_index("104f65d3-bedb-4dc5-a5dd-8ab9fe796af4")
}

fn charges(e: &Engine<RegistryLookup>) -> u16 {
    let immard = e.state().object(kit::obj(e, P0, card())).unwrap();
    immard.counters.get(CounterKind::Charge)
}

/// Immard, which carries a counter, attacks and the counter is removed.
#[track_caller]
fn let_go() -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[card()], &[WURM], &[], &[]);
    let immard = kit::obj(&e, P0, card());
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    let object = state.object_mut(immard).unwrap();
    object.counters.add(CounterKind::Charge, 1);
    e.refresh_offer();
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(immard, Defender::Player(P1))],
        },
    )
    .expect("it attacks");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![immard],
        },
    )
    .expect("the counter may be removed");
    assert_eq!(charges(&e), 0);
    assert!(
        matches!(e.pending(), Pending::ChooseCastMode { options, .. } if options.len() == 2),
        "{:?}",
        e.pending()
    );
    e
}

/// "Whenever Immard enters ..., put a charge counter on it": there is none to
/// remove yet, so nothing is asked.
#[test]
fn it_enters_and_takes_a_counter() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Blue, 2),
            (ManaColor::Red, 1),
            (ManaColor::White, 1),
        ],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(charges(&e), 1);
}

/// "Immard deals 4 damage to any target."
#[test]
fn a_removed_counter_is_four_damage() {
    let mut e = let_go();
    e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
    let wurm = kit::obj(&e, P1, WURM);
    kit::aim(&mut e, &[wurm], &[]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard);
}

/// "Immard gains lifelink and indestructible until end of turn": it survives
/// the Wurm and gains its controller 4 life.
#[test]
fn or_lifelink_and_indestructible_for_the_turn() {
    let mut e = let_go();
    e.apply(P0, PlayerAction::ChooseMode(1)).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let (immard, wurm) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, WURM));
    kit::block(&mut e, &[(wurm, immard)]);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(kit::life(&e, P0), 24);
    assert_eq!(kit::obj(&e, P0, card()), immard);
    assert_eq!(kit::damage_on(&e, immard), 6);
}

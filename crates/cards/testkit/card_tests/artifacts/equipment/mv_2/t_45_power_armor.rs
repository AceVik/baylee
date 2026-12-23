//! T-45 Power Armor: energy keeps the wearer moving.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("370aced9-d8bc-4abe-b648-4c62b5aee5ba")
}

/// "Equipped creature gets +3/+3 and doesn't untap during its controller's
/// untap step." and "At the beginning of your upkeep, you may pay {E}. If you
/// do, untap equipped creature, then put your choice of a menace, trample, or
/// lifelink counter on it."
#[test]
fn energy_untaps_the_wearer_and_adds_a_counter() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(e.state().players[0].energy, 2);
    kit::use_ability(&mut e, P0, card(), 4, &[mine], &[]);
    assert_eq!(pt(&e, mine), (5, 5));
    strike(&mut e, &[mine]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    assert_eq!(e.state().turn.active, P0);
    assert_eq!(kit::life(&e, P1), 15);
    assert!(kit::tapped(&e, mine), "the untap step passed it by");
    e.apply(P0, PlayerAction::ChooseNumber(1)).unwrap();
    let Pending::ChooseCounterKind { choices, .. } = e.pending().clone() else {
        panic!("a counter was to be chosen, got {:?}", e.pending());
    };
    assert_eq!(
        choices,
        vec![
            CounterKind::Menace,
            CounterKind::Trample,
            CounterKind::Lifelink
        ]
    );
    e.apply(P0, PlayerAction::ChooseCounterKind(CounterKind::Trample))
        .unwrap();
    kit::settle(&mut e);
    assert!(!kit::tapped(&e, mine));
    assert_eq!(counters_on(&e, mine, CounterKind::Trample), 1);
    assert_eq!(e.state().players[0].energy, 1);
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

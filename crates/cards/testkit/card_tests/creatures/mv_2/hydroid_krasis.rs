//! `creatures/mv_2/hydroid_krasis.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::partials_w2c_kit::float;
use baylee_core::mana::ManaColor;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn krasis() -> CardIndex {
    card_index("6bd872b2-5c40-4e11-9a7f-0136a51b0642")
}

/// A game with the Krasis on the stack for an X of `x`, its trigger above it.
fn cast(x: u32) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = Duel::new(SEED, steadfast_guard())
        .battlefield(1, &[island(), island()])
        .hand(0, &[krasis(), ephemerate()])
        .hand(1, &[counterspell()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    float(&mut e, P0, ManaColor::Green, x + 1);
    float(&mut e, P0, ManaColor::Blue, 1);
    let krasis = in_hand(&e, P0, krasis()).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: krasis })
        .expect("the Krasis is castable");
    e.apply(P0, PlayerAction::ChooseNumber(x))
        .expect("X is affordable");
    assert_eq!(e.state().zones.list(ZoneLocation::Stack).len(), 2);
    (e, krasis)
}

fn hand(e: &Engine<RegistryLookup>) -> usize {
    e.state().zones.list(ZoneLocation::Hand(P0)).len()
}

/// Life and cards come before the spell resolves, half of X each and rounded
/// down; then it enters with all of X, a flying trampler.
#[test]
fn the_krasis_pays_out_half_of_x_and_enters_with_x_counters() {
    for (x, half) in [(5, 2), (4, 2), (1, 0)] {
        let (mut e, krasis) = cast(x);
        let (held, library) = (hand(&e), library_size(&e, P0));
        pass_until(&mut e, |e| {
            e.state().zones.list(ZoneLocation::Stack).len() == 1
        });
        assert_eq!(e.state().object(krasis).unwrap().zone, Zone::Stack);
        let drawn = usize::try_from(half).unwrap();
        assert_eq!(e.state().players[0].life, 20 + half, "X is {x}");
        assert_eq!(hand(&e), held + drawn);
        assert_eq!(library_size(&e, P0), library - drawn);
        pass_until(&mut e, stack_is_empty);
        let size = i16::try_from(x).unwrap();
        assert_eq!(pt(&e, krasis), (size, size));
        let words = keywords(&e, krasis);
        assert!(words.contains(KeywordSet::FLYING) && words.contains(KeywordSet::TRAMPLE));
        assert_eq!(e.state().players[0].life, 20 + half, "once");
    }
}

/// Countered in response, the Krasis is gone and the trigger still pays out.
#[test]
fn a_countered_krasis_still_pays_out() {
    let (mut e, krasis) = cast(6);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    assert_eq!(e.state().zones.list(ZoneLocation::Stack).len(), 2);
    tap_all_mana(&mut e, P1);
    let counter = in_hand(&e, P1, counterspell()).unwrap();
    e.apply(P1, PlayerAction::CastSpell { card: counter })
        .unwrap();
    e.apply(
        P1,
        PlayerAction::ChooseTargets {
            objects: vec![krasis],
            players: vec![],
        },
    )
    .expect("the creature spell is a target");
    pass_until(&mut e, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
    });
    assert_eq!(e.state().object(krasis).unwrap().zone, Zone::Graveyard);
    assert_eq!(e.state().players[0].life, 20, "not yet");
    let held = hand(&e);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[0].life, 23);
    assert_eq!(hand(&e), held + 3);
}

/// Entering other than by being cast it has an X of 0 and dies, and nobody
/// gains anything.
#[test]
fn a_krasis_that_was_not_cast_is_nothing() {
    let (mut e, krasis) = cast(2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, krasis), (2, 2));
    let held = hand(&e);
    float(&mut e, P0, ManaColor::White, 1);
    cast_with_floating(&mut e, P0, ephemerate());
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        e.apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![krasis],
                players: vec![],
            },
        )
        .unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(krasis).unwrap().zone, Zone::Graveyard);
    assert_eq!(e.state().players[0].life, 21);
    assert_eq!(hand(&e), held - 1, "only Ephemerate left the hand");
}

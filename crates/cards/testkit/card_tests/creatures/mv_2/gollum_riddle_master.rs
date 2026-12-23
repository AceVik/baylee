//! Gollum: odd or even, and three riddles that are each asked once.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const GOLLUM: CardIndex = index::GOLLUM_RIDDLE_MASTER;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ORNITHOPTER: CardIndex = index::ORNITHOPTER;
const ODD: usize = 0;
const EVEN: usize = 1;

/// Comes to a choice of modes and gives `answer`; what was offered.
fn choose(e: &mut Engine<RegistryLookup>, answer: usize) -> Vec<CastModeKind> {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, P0);
    e.apply(P0, PlayerAction::ChooseMode(answer)).unwrap();
    options.into_iter().map(|option| option.kind).collect()
}

/// Gollum cast by `P0`, who chooses `quality`.
fn arrives(quality: usize, theirs: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[], &[], &[GOLLUM, ORNITHOPTER], theirs);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, GOLLUM);
    assert_eq!(choose(&mut e, quality).len(), 2);
    kit::settle(&mut e);
    e
}

fn counters(e: &Engine<RegistryLookup>) -> u16 {
    let gollum = e.state().object(kit::obj(e, P0, GOLLUM)).unwrap();
    gollum.counters.get(CounterKind::P1P1)
}

/// "Choose one that hasn't been chosen": three, two, the last one without a
/// question, and then nothing. "Zero is even", and my own spells ask nothing.
#[test]
fn each_riddle_is_asked_once() {
    let mut e = arrives(
        EVEN,
        &[ORNITHOPTER, ORNITHOPTER, BEARS, BEARS, index::SHOCK],
    );
    cast_with_floating(&mut e, P0, ORNITHOPTER);
    kit::settle(&mut e);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, index::SHOCK, &[], &[P0]);
    assert_eq!((counters(&e), kit::life(&e, P0)), (0, 18), "one is odd");

    let held = kit::cards_in_hand(&e, P0);
    cast_with_floating(&mut e, P1, ORNITHOPTER);
    assert_eq!(choose(&mut e, 2).len(), 3);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), held + 1);

    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P1, BEARS);
    assert_eq!(choose(&mut e, 1).len(), 2);
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 18));

    for _ in 0..2 {
        kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
        let next = if in_hand(&e, P1, BEARS).is_some() {
            BEARS
        } else {
            ORNITHOPTER
        };
        cast_with_floating(&mut e, P1, next);
        kit::resolve_with(&mut e, &[]);
        assert_eq!(counters(&e), 1, "the last one, and then no more");
    }
    assert_eq!(kit::cards_in_hand(&e, P0), held + 1);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 18));
}

/// With "odd" the even ones pass. A riddle already asked is answered though
/// Gollum is gone by then (CR 113.7a).
#[test]
fn a_riddle_outlives_him() {
    let shock = index::SHOCK;
    let mut e = arrives(ODD, &[BEARS, shock, shock]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P1, BEARS, &[], &[]);
    let held = kit::cards_in_hand(&e, P0);
    let gollum = kit::obj(&e, P0, GOLLUM);

    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, shock);
    kit::aim(&mut e, &[gollum], &[]);
    assert_eq!(choose(&mut e, 2).len(), 3);
    // The draw waits on the stack while the second one kills him.
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    assert_eq!(kit::cards_in_hand(&e, P0), held);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, shock);
    kit::aim(&mut e, &[gollum], &[]);
    assert_eq!(choose(&mut e, 1).len(), 2);
    pass_until(&mut e, |e| kit::zone_of(e, gollum) != Zone::Battlefield);
    assert_eq!(kit::cards_in_hand(&e, P0), held, "still on the stack");
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), held + 1);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (22, 18));
}

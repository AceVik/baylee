//! `shadow_of_the_goblin.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Passes on, giving up the first cards wherever cards are asked for, until
/// `until` holds.
fn discard_on(e: &mut Engine<RegistryLookup>, until: impl Fn(&Engine<RegistryLookup>) -> bool) {
    for _ in 0..200 {
        match e.pending().clone() {
            Pending::Priority { .. } if until(e) => return,
            Pending::Priority { .. } => lk::pass_once(e),
            Pending::ChooseCards { options, min, .. } => {
                lk::choose(e, &options[..usize::from(min)]);
            }
            Pending::ChooseAttackers { player, .. } => {
                let attackers = vec![];
                e.apply(player, PlayerAction::DeclareAttackers { attackers })
                    .unwrap();
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    panic!("never got there: {:?}", e.pending());
}

fn with_shadow(hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let shadow = card_index("f343b6f9-41c3-419b-a57c-a7b08603ef5c");
    let hand = [&[shadow], hand].concat();
    let mut e = lk::game_now(SEED, &[], &[], &hand, &[]);
    lk::float(&mut e, P0, &[(ManaColor::Red, 7)]);
    lk::cast_at(&mut e, P0, shadow, &[], &[]);
    e
}

/// "Anywhere other than your hand": a flashback spell costs each opponent
/// 1 life, the same spell from the hand costs nothing.
#[test]
fn only_what_does_not_come_from_the_hand_hurts() {
    let looting = index::FAITHLESS_LOOTING;
    let mut e = with_shadow(&[looting, looting]);
    let life = lk::life(&e, P1);
    let held = in_hand(&e, P0, looting).unwrap();
    let flashback = lk::into_graveyard(&mut e, P0, looting);
    let cast = if held == flashback {
        in_hand(&e, P0, looting).unwrap()
    } else {
        held
    };
    lk::cast_card(&mut e, P0, cast, &[], &[], &[]);
    discard_on(&mut e, stack_is_empty);
    assert_eq!(lk::life(&e, P1), life);
    lk::cast_card(&mut e, P0, flashback, &[], &[], &[]);
    discard_on(&mut e, stack_is_empty);
    assert_eq!(lk::life(&e, P1), life - 1);
}

/// "Discard a card. If you do, draw a card": the hand stays as large as the
/// turn's draw made it.
#[test]
fn the_first_main_phase_trades_a_card() {
    let mut e = with_shadow(&[index::GRIZZLY_BEARS]);
    let bears = in_hand(&e, P0, index::GRIZZLY_BEARS).unwrap();
    discard_on(&mut e, |e| e.state().turn.active == P1);
    let held = lk::cards_in_hand(&e, P0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { player: P0, .. })
    });
    assert_eq!(e.state().turn.phase, Phase::FirstMain);
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::cards_in_hand(&e, P0), held + 1, "the turn's draw only");
}

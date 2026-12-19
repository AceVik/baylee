//! `creatures/enchantments/mv_5/keranos_god_of_storms.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

use baylee_engine::event::GameEvent;

fn keranos() -> CardIndex {
    card_index("2bd6f13a-ae02-426d-8f99-c20c5c08cf55")
}

fn is_creature(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .expect("object exists")
        .characteristics()
        .types
        .contains(baylee_core::types::TypeSet::CREATURE)
}

fn hand(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// Every card shown to the table so far.
fn revealed(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    e.state()
        .journal
        .entries()
        .iter()
        .filter_map(|entry| match &entry.event {
            GameEvent::Revealed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// Casts Ancestral Recall at P0 off floating mana and resolves the spell
/// alone.
fn recall(e: &mut Engine<RegistryLookup>) {
    lk::float(e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(e, P0, index::ANCESTRAL_RECALL);
    e.apply(P0, PlayerAction::ChoosePlayer(P0)).unwrap();
    for _ in 0..2 {
        let Pending::Priority { player, .. } = *e.pending() else {
            panic!("expected priority, got {:?}", e.pending());
        };
        e.apply(player, PlayerAction::PassPriority).unwrap();
    }
}

/// "As long as your devotion to blue and red is less than seven, Keranos
/// isn't a creature.": two from himself, three from Ball Lightning, two from
/// Ember Hauler.
#[test]
fn keranos_is_a_creature_from_seven_devotion_to_blue_and_red() {
    let mut e = lk::game_now(
        SEED,
        &[keranos(), index::BALL_LIGHTNING],
        &[],
        &[index::EMBER_HAULER],
        &[],
    );
    let god = lk::obj(&e, P0, keranos());
    assert!(!is_creature(&e, god), "five is less than seven");
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, P0, index::EMBER_HAULER, &[], &[]);
    assert!(is_creature(&e, god), "seven is not");
}

/// A land drawn first: revealed, and a card is drawn. The second and third
/// card of the same spell, and the card the trigger draws, are not revealed.
#[test]
fn keranos_reveals_a_land_drawn_first_and_draws_a_card() {
    let mut e = lk::game_now(
        SEED,
        &[keranos()],
        &[],
        &[index::ANCESTRAL_RECALL, index::ANCESTRAL_RECALL],
        &[],
    );
    let top = *e
        .state()
        .zones
        .list(ZoneLocation::Library(P0))
        .last()
        .unwrap();
    let before = hand(&e, P0);
    recall(&mut e);
    assert_eq!(revealed(&e), [top], "the first card, and only it");
    assert_eq!(
        e.state().zones.list(ZoneLocation::Stack).len(),
        1,
        "one trigger waits"
    );
    lk::settle(&mut e);
    assert_eq!(hand(&e, P0), before - 1 + 3 + 1);

    let before = hand(&e, P0);
    recall(&mut e);
    lk::settle(&mut e);
    assert_eq!(hand(&e, P0), before - 1 + 3, "no longer the first card");
    assert_eq!(revealed(&e), [top]);
}

/// A nonland card drawn first: 3 damage to any target, and no extra card.
#[test]
fn keranos_deals_three_damage_for_a_nonland_card() {
    for at_player in [true, false] {
        let mut e = lk::game_now(
            SEED,
            &[keranos()],
            &[index::HILL_GIANT],
            &[index::ANCESTRAL_RECALL, index::GRIZZLY_BEARS],
            &[],
        );
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        let bears = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
        let before = hand(&e, P0);
        recall(&mut e);
        assert_eq!(revealed(&e), [bears]);
        if at_player {
            lk::aim(&mut e, &[], &[P1]);
        } else {
            lk::aim(&mut e, &[giant], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(hand(&e, P0), before - 1 + 3, "no card for a nonland");
        assert_eq!(lk::life(&e, P1), if at_player { 17 } else { 20 });
        assert_eq!(
            lk::zone_of(&e, giant),
            if at_player {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

/// "on each of your turns": P1's draw on P1's turn and P0's first draw on
/// P1's turn reveal nothing; P0's next draw step does.
#[test]
fn keranos_reveals_nothing_on_the_opponents_turn() {
    let mut e = lk::game_now(SEED, &[keranos()], &[], &[index::ANCESTRAL_RECALL], &[]);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    assert!(revealed(&e).is_empty(), "the opponent's own draw");
    let before = hand(&e, P0);
    recall(&mut e);
    lk::settle(&mut e);
    assert_eq!(hand(&e, P0), before - 1 + 3);
    assert!(revealed(&e).is_empty(), "not one of your turns");

    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(revealed(&e).len(), 1, "the card of P0's draw step");
}

/// Keranos entering after the turn's first draw has nothing to reveal: the
/// next card drawn that turn is not the first.
#[test]
fn keranos_entering_after_the_first_draw_reveals_nothing_that_turn() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[keranos(), index::ANCESTRAL_RECALL, index::ANCESTRAL_RECALL],
        &[],
    );
    recall(&mut e);
    lk::settle(&mut e);
    lk::float(
        &mut e,
        P0,
        &[
            (ManaColor::Colorless, 3),
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
        ],
    );
    lk::cast_at(&mut e, P0, keranos(), &[], &[]);
    assert!(on_battlefield(&e, P0, keranos()).is_some());
    let before = hand(&e, P0);
    recall(&mut e);
    lk::settle(&mut e);
    assert_eq!(hand(&e, P0), before - 1 + 3);
    assert!(revealed(&e).is_empty());
}

//! `creatures/enchantments/mv_3/athreos_god_of_passage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn athreos() -> CardIndex {
    card_index("af206aed-1f58-4f5a-ba42-0e0d1f282940")
}

fn is_creature(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .expect("object exists")
        .characteristics()
        .types
        .contains(baylee_core::types::TypeSet::CREATURE)
}

/// Sends `dying` to its graveyard, aims Athreos at P1 and stops at P1's
/// payment question.
fn ask(e: &mut Engine<RegistryLookup>, dying: ObjectId) {
    baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), dying);
    let Pending::Priority { player, .. } = *e.pending() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    e.apply(player, PlayerAction::PassPriority).unwrap();
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    lk::aim(e, &[], &[P1]);
    pass_until(e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    let Pending::YesNo { player, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(*player, P1, "the targeted opponent decides");
}

/// "As long as your devotion to white and black is less than seven, Athreos
/// isn't a creature.": {W}{B} is two, Benalish Marshal's {W}{W}{W} five and
/// White Knight's {W}{W} exactly seven.
#[test]
fn athreos_is_a_creature_from_seven_devotion_to_white_and_black() {
    let mut e = lk::game_now(
        SEED,
        &[athreos(), index::BENALISH_MARSHAL],
        &[],
        &[index::WHITE_KNIGHT],
        &[],
    );
    let god = lk::obj(&e, P0, athreos());
    assert!(!is_creature(&e, god), "five is less than seven");
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, P0, index::WHITE_KNIGHT, &[], &[]);
    assert!(is_creature(&e, god), "seven is not");
    kill(&mut e, god);
    assert!(
        on_battlefield(&e, P0, athreos()).is_some(),
        "and he is indestructible"
    );
}

/// The opponent declines, or cannot pay: the creature comes back to the hand.
#[test]
fn athreos_returns_your_creature_unless_the_opponent_pays() {
    for pays in [false, true] {
        let mut e = lk::game_now(SEED, &[athreos(), index::GRIZZLY_BEARS], &[], &[], &[]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        ask(&mut e, bears);
        lk::yes_no(&mut e, pays);
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P1), if pays { 17 } else { 20 });
        assert_eq!(
            lk::zone_of(&e, bears),
            if pays { Zone::Graveyard } else { Zone::Hand }
        );
    }

    // Two life is not three: nobody is asked.
    let mut e = lk::game_now(SEED, &[athreos(), index::GRIZZLY_BEARS], &[], &[], &[]);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    e.dev_state_mut(P0).unwrap().players[1].life = 2;
    baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), bears);
    e.apply(P0, PlayerAction::PassPriority).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), 2);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
}

/// "Another creature you own": P1's creature that P0 stole is not P0's, and
/// its death asks nobody.
#[test]
fn athreos_ignores_a_creature_you_control_but_do_not_own() {
    let mut e = lk::game_now(
        SEED,
        &[athreos()],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::ACT_OF_TREASON],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut e, P0, index::ACT_OF_TREASON, &[bears], &[]);
    assert!(
        on_battlefield(&e, P0, index::GRIZZLY_BEARS).is_some(),
        "P0 controls the Bears"
    );
    // `kill` panics at any question it does not know.
    kill(&mut e, bears);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    kill(&mut e, giant);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
}

/// P0's own creature dying under P1's control is still one P0 owns: it
/// comes back to P0's hand.
#[test]
fn athreos_returns_a_creature_you_own_that_an_opponent_controls() {
    let mut e = lk::game_now(
        SEED,
        &[athreos(), index::GRIZZLY_BEARS],
        &[],
        &[],
        &[index::ACT_OF_TREASON],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    reach_their_main_phase(&mut e, P1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    lk::float(&mut e, P1, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut e, P1, index::ACT_OF_TREASON, &[bears], &[]);
    assert!(on_battlefield(&e, P1, index::GRIZZLY_BEARS).is_some());
    ask(&mut e, bears);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert!(in_hand(&e, P0, index::GRIZZLY_BEARS).is_some());
}

/// With two opponents P0 chooses which one may pay, and only that one is
/// asked.
#[test]
fn athreos_asks_the_opponent_you_target() {
    let third = PlayerId::new(2);
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[athreos(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), bears);
    e.apply(P0, PlayerAction::PassPriority).unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player,
        player_options,
        ..
    } = e.pending()
    else {
        unreachable!()
    };
    assert_eq!(*player, P0);
    assert_eq!(player_options, &[P1, third], "either opponent, never P0");
    lk::aim(&mut e, &[], &[third]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert!(matches!(e.pending(), Pending::YesNo { player, .. } if *player == third));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(
        (lk::life(&e, P1), lk::life(&e, third)),
        (20, 17),
        "the targeted opponent paid"
    );
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
}

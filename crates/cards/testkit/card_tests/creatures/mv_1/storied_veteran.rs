//! `cards/creatures/mv_1/storied_veteran.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn storied_veteran() -> CardIndex {
    card_index("b1012ac3-77f8-4384-b947-84c094d6b59e")
}

const ONE_BLACK: &[(ManaColor, u32)] = &[(ManaColor::Black, 1)];

fn offered(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { legal, .. } if legal.castable.contains(&card))
}

/// Puts player 0's copy into the graveyard and walks to their second main
/// phase, so that the game has taken notice of it.
fn buried(e: &mut Engine<RegistryLookup>) -> ObjectId {
    let veteran = kit::into_graveyard(e, P0, storied_veteran());
    pass_until(e, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    veteran
}

fn cast(e: &mut Engine<RegistryLookup>, card: ObjectId) {
    kit::float(e, P0, ONE_BLACK);
    e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
}

/// From the graveyard it comes with the counter, and the next death exiles
/// it. From the hand it comes without.
#[test]
fn only_a_cast_from_the_graveyard_brings_the_finality_counter() {
    let card = storied_veteran();
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[
            card,
            index::MURDER,
            index::MURDER,
            index::MURDER,
            index::UNSUMMON,
        ],
        &[],
    );
    let veteran = in_hand(&e, P0, card).unwrap();
    let murder = |e: &mut Engine<RegistryLookup>| {
        kit::float(e, P0, &[(ManaColor::Black, 3)]);
        kit::cast_at(e, P0, index::MURDER, &[veteran], &[]);
    };
    cast(&mut e, veteran);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, veteran, CounterKind::Finality), 0);
    murder(&mut e);
    assert_eq!(kit::zone_of(&e, veteran), Zone::Graveyard);

    assert!(!offered(&e, veteran), "it still costs its mana");
    cast(&mut e, veteran);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, veteran), Zone::Battlefield);
    assert_eq!(counters_on(&e, veteran, CounterKind::Finality), 1);
    // A return to the hand is no death, and the counter stays behind.
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, index::UNSUMMON, &[veteran], &[]);
    assert_eq!(kit::zone_of(&e, veteran), Zone::Hand);
    cast(&mut e, veteran);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, veteran, CounterKind::Finality), 0);
    murder(&mut e);
    cast(&mut e, veteran);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, veteran, CounterKind::Finality), 1);
    murder(&mut e);
    assert_eq!(kit::zone_of(&e, veteran), Zone::Exile);
}

/// The permission changes nothing else: a creature spell waits for its own
/// main phase, and only its owner may cast it.
#[test]
fn timing_and_owner_stay_as_they_are() {
    let card = storied_veteran();
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[card]);
    let theirs = kit::into_graveyard(&mut e, P1, card);
    let mine = buried(&mut e);
    kit::float(&mut e, P0, ONE_BLACK);
    assert!(offered(&e, mine));
    assert!(!offered(&e, theirs));
    kit::to_step(&mut e, P0, Step::End);
    kit::float(&mut e, P0, ONE_BLACK);
    assert!(!offered(&e, mine));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, ONE_BLACK);
    assert!(!offered(&e, mine));
}

/// Countered, it goes back to the graveyard and may be cast again.
#[test]
fn a_countered_veteran_may_try_again() {
    let card = storied_veteran();
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[index::COUNTERSPELL]);
    let veteran = buried(&mut e);
    cast(&mut e, veteran);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P1, index::COUNTERSPELL, &[veteran], &[]);
    assert_eq!(kit::zone_of(&e, veteran), Zone::Graveyard);
    cast(&mut e, veteran);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, veteran, CounterKind::Finality), 1);
}

/// "If you do" is about this permission. Karador offers another for
/// the same card: whoever casts it that way gets it without the counter.
#[test]
fn another_permission_brings_no_counter() {
    for own in [true, false] {
        let card = storied_veteran();
        let mut e = kit::game_now(SEED, &[index::KARADOR_GHOST_CHIEFTAIN], &[], &[card], &[]);
        let veteran = buried(&mut e);
        let karador = kit::obj(&e, P0, index::KARADOR_GHOST_CHIEFTAIN);
        cast(&mut e, veteran);
        let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
            panic!("which permission is used, got {:?}", e.pending());
        };
        let by = if own { veteran } else { karador };
        let mode = options
            .iter()
            .find(|o| o.kind == baylee_engine::choice::CastModeKind::Permission(Some(by)))
            .expect("both permissions are offered");
        e.apply(
            P0,
            PlayerAction::ChooseMode(usize::try_from(mode.index).unwrap()),
        )
        .unwrap();
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, veteran), Zone::Battlefield);
        assert_eq!(
            counters_on(&e, veteran, CounterKind::Finality),
            u16::from(own)
        );
    }
}

/// It can't block, and it may attack.
#[test]
fn it_attacks_but_never_blocks() {
    let card = storied_veteran();
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, card],
        &[card, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let mine = kit::obj(&e, P0, card);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let offer = kit::attack(&mut e, &[mine, bears]);
    let theirs = kit::obj(&e, P1, card);
    let blocker = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    assert!(kit::may_block(&offer, blocker, bears));
    assert!(!kit::may_block(&offer, theirs, bears));
    assert!(!kit::may_block(&offer, theirs, mine));
}

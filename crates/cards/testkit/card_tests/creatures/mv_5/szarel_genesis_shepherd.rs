//! `cards/creatures/mv_5/szarel_genesis_shepherd.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn szarel() -> CardIndex {
    card_index("1f3c3365-7dc8-47e1-b304-2a09aa229292")
}

/// Szarel beside an Ashnod's Altar, Grizzly Bears and a Gray Ogre, against a
/// Hill Giant, on player 0's turn.
#[track_caller]
fn board(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 4]) {
    let own = [
        szarel(),
        index::ASHNOD_S_ALTAR,
        index::GRIZZLY_BEARS,
        index::GRAY_OGRE,
    ];
    let e = lk::game_at(revision, SEED, &own, &[index::HILL_GIANT], &[], &[]);
    let ids = [
        lk::obj(&e, lk::P0, szarel()),
        lk::obj(&e, lk::P0, index::GRIZZLY_BEARS),
        lk::obj(&e, lk::P0, index::GRAY_OGRE),
        lk::obj(&e, lk::P1, index::HILL_GIANT),
    ];
    (e, ids)
}

/// Sacrifices `creature` to the Altar and goes on to what that asks.
#[track_caller]
fn sacrifice(e: &mut Engine<RegistryLookup>, creature: ObjectId) {
    activate(e, lk::P0, index::ASHNOD_S_ALTAR, 0);
    lk::choose(e, &[creature]);
    assert_eq!(lk::zone_of(e, creature), Zone::Graveyard);
    lk::go_on(e);
}

/// The targets the pending question offers, "up to one" of them.
#[track_caller]
fn offered(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let Pending::ChooseTargets {
        ref options,
        min,
        max,
        ..
    } = *e.pending()
    else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 1), "up to one");
    options.clone()
}

/// "Whenever you sacrifice another nontoken permanent during your turn, put a
/// number of +1/+1 counters equal to Szarel's power on up to one other target
/// creature": anybody's, never Szarel.
#[test]
fn szarel_grows_anybodys_other_creature_for_a_sacrifice() {
    let (mut e, [_, bears, ogre, giant]) = board(RULES_REVISION);
    sacrifice(&mut e, bears);
    let menu = offered(&e);
    assert_eq!(menu.len(), 2, "{menu:?}");
    assert!(menu.contains(&ogre) && menu.contains(&giant));
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, giant, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, giant), (5, 5));
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 0);
}

/// "During your turn": a sacrifice in the opponent's turn grows nothing.
#[test]
fn szarel_sees_no_sacrifice_in_the_opponents_turn() {
    let (mut e, [_, bears, _, giant]) = board(RULES_REVISION);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    sacrifice(&mut e, bears);
    assert!(stack_is_empty(&e));
    assert_eq!(counters_on(&e, giant, CounterKind::P1P1), 0);
}

/// "Flying" and "You may play lands from your graveyard."
#[test]
fn szarel_flies_and_plays_lands_from_the_graveyard() {
    let own = [szarel()];
    let mut e = lk::game_at(RULES_REVISION, SEED, &own, &[], &[index::MOUNTAIN], &[]);
    assert!(keywords(&e, lk::obj(&e, lk::P0, szarel())).contains(KeywordSet::FLYING));
    let mountain = lk::into_graveyard(&mut e, lk::P0, index::MOUNTAIN);
    e.apply(lk::P0, PlayerAction::PlayLand { card: mountain })
        .unwrap();
    assert_eq!(lk::zone_of(&e, mountain), Zone::Battlefield);
}

/// `COMPAT(rules_revision 8)`: below it only its controller's creatures were
/// offered.
#[test]
fn below_revision_8_szarel_grows_only_an_own_creature() {
    let (mut e, [_, bears, ogre, giant]) = board(7);
    sacrifice(&mut e, bears);
    assert_eq!(offered(&e), [ogre]);
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    lk::aim(&mut e, &[ogre], &[]);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 2);
}

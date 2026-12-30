//! `cards/creatures/mv_3/kenku_artificer.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

use baylee_core::generated::subtypes;

fn kenku_artificer() -> CardIndex {
    card_index("e262b226-9463-40a9-95b2-fe2c3eafc043")
}

/// Kenku Artificer cast by player 0 beside a Sol Ring and an Ornithopter,
/// against a Mind Stone: it has entered and asks for its target. Returns the
/// Ring and the Stone, and what is offered.
#[track_caller]
fn aiming(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 2], Vec<ObjectId>) {
    let own = [index::SOL_RING, index::ORNITHOPTER];
    let other = [index::MIND_STONE];
    let mut e = lk::game_at(revision, SEED, &own, &other, &[kenku_artificer()], &[]);
    let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 2)];
    lk::float(&mut e, lk::P0, &mana);
    lk::cast_until_asked(&mut e, lk::P0, kenku_artificer());
    let ids = [
        lk::obj(&e, lk::P0, index::SOL_RING),
        lk::obj(&e, lk::P1, index::MIND_STONE),
    ];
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
    let options = options.clone();
    (e, ids, options)
}

/// "Put three +1/+1 counters on up to one target noncreature artifact. That
/// artifact becomes a 0/0 Homunculus artifact creature with flying": anybody's,
/// and it stays theirs.
#[test]
fn kenku_artificer_makes_a_homunculus_of_anybodys_artifact() {
    for (which, seat) in [(0, lk::P0), (1, lk::P1)] {
        let (mut e, ids, menu) = aiming(RULES_REVISION);
        assert_eq!(menu.len(), 2, "no Ornithopter: {menu:?}");
        assert!(ids.iter().all(|id| menu.contains(id)));
        lk::aim(&mut e, &[ids[which]], &[]);
        lk::settle(&mut e);
        let made = e.state().object(ids[which]).expect("it is still there");
        assert_eq!(made.controller, seat);
        let now = made.characteristics();
        assert!(
            now.types
                .contains(TypeSet::ARTIFACT.union(TypeSet::CREATURE))
        );
        assert!(now.subtypes.contains(subtypes::creature::HOMUNCULUS));
        assert!(now.keywords.contains(KeywordSet::FLYING));
        assert_eq!(counters_on(&e, ids[which], CounterKind::P1P1), 3);
        assert_eq!(pt(&e, ids[which]), (3, 3));
    }
}

/// "Up to one": none is an answer.
#[test]
fn kenku_artificer_may_leave_every_artifact_alone() {
    let (mut e, ids, _) = aiming(RULES_REVISION);
    lk::aim(&mut e, &[], &[]);
    lk::settle(&mut e);
    for id in ids {
        assert_eq!(counters_on(&e, id, CounterKind::P1P1), 0);
    }
}

/// `COMPAT(rules_revision 8)`: below it only its controller's artifact was
/// offered.
#[test]
fn below_revision_8_kenku_artificer_takes_only_an_own_artifact() {
    let (mut e, [ring, stone], menu) = aiming(7);
    assert_eq!(menu, [ring]);
    let refused = PlayerAction::ChooseTargets {
        objects: vec![stone],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    lk::aim(&mut e, &[ring], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, ring), (3, 3));
}

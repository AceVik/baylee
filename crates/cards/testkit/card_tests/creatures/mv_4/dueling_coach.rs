//! `cards/creatures/mv_4/dueling_coach.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn dueling_coach() -> CardIndex {
    card_index("aae4dd38-3b35-4c92-a0d4-5d37cfd93df8")
}

/// Dueling Coach cast by player 0 beside Grizzly Bears, against a Hill Giant:
/// it has entered and asks for its target. Returns Coach, Bears and Giant, and
/// what is offered.
#[track_caller]
fn aiming(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 3], Vec<ObjectId>) {
    let (own, other) = ([index::GRIZZLY_BEARS], [index::HILL_GIANT]);
    let mut e = lk::game_at(revision, SEED, &own, &other, &[dueling_coach()], &[]);
    let mana = [(ManaColor::White, 1), (ManaColor::Colorless, 3)];
    lk::float(&mut e, lk::P0, &mana);
    lk::cast_until_asked(&mut e, lk::P0, dueling_coach());
    let ids = [
        lk::obj(&e, lk::P0, dueling_coach()),
        lk::obj(&e, lk::P0, index::GRIZZLY_BEARS),
        lk::obj(&e, lk::P1, index::HILL_GIANT),
    ];
    let Pending::ChooseTargets { ref options, .. } = *e.pending() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    let options = options.clone();
    (e, ids, options)
}

/// "When this creature enters, put a +1/+1 counter on target creature."
#[test]
fn dueling_coach_puts_a_counter_on_anybodys_creature() {
    for (which, grown) in [(0, (3, 3)), (1, (3, 3)), (2, (4, 4))] {
        let (mut e, ids, menu) = aiming(RULES_REVISION);
        assert_eq!(menu.len(), 3, "{menu:?}");
        assert!(ids.iter().all(|id| menu.contains(id)));
        lk::aim(&mut e, &[ids[which]], &[]);
        lk::settle(&mut e);
        assert_eq!(pt(&e, ids[which]), grown);
        let counters = ids.map(|id| counters_on(&e, id, CounterKind::P1P1));
        assert_eq!(counters.iter().sum::<u16>(), 1);
    }
}

/// "{4}{W}, {T}: Put a +1/+1 counter on each creature you control with a +1/+1
/// counter on it": not on one without, and not on an opponent's.
#[test]
fn dueling_coach_adds_to_the_own_creatures_with_a_counter() {
    let own = [dueling_coach(), index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let mut e = lk::game_at(RULES_REVISION, SEED, &own, &[index::HILL_GIANT], &[], &[]);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let ogre = lk::obj(&e, lk::P0, index::GRAY_OGRE);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    for id in [bears, giant] {
        lk::set_counters(&mut e, id, CounterKind::P1P1, 1);
    }
    let mana = [(ManaColor::White, 1), (ManaColor::Colorless, 4)];
    lk::float(&mut e, lk::P0, &mana);
    lk::use_ability(&mut e, lk::P0, dueling_coach(), 1, &[], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(lk::tapped(&e, lk::obj(&e, lk::P0, dueling_coach())));
    let counters = [bears, ogre, giant].map(|id| counters_on(&e, id, CounterKind::P1P1));
    assert_eq!(counters, [2, 0, 1]);
}

/// `COMPAT(rules_revision 8)`: below it only its controller's creatures were
/// offered.
#[test]
fn below_revision_8_dueling_coach_takes_only_an_own_creature() {
    let (mut e, [coach, bears, giant], menu) = aiming(7);
    assert_eq!(menu.len(), 2, "{menu:?}");
    assert!(menu.contains(&coach) && menu.contains(&bears));
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, bears), (3, 3));
}

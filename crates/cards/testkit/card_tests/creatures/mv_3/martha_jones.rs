//! `cards/creatures/mv_3/martha_jones.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// Martha Jones enters beside the Bears and her Clue is sacrificed. Hands
/// back the question for the trigger's target.
fn clue_sacrificed(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>, [ObjectId; 2]) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[grizzly_bears()],
        &[gray_ogre()],
        &[index::MARTHA_JONES],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 5)]);
    lk::cast_at(&mut e, lk::P0, index::MARTHA_JONES, &[], &[]);
    let [clue] = tokens_of(&e, lk::P0)[..] else {
        panic!("she investigates once");
    };
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: clue,
            ability_index: 0,
        },
    )
    .unwrap();
    let options = pass_until_targets(&mut e, lk::P0);
    let both = [
        lk::obj(&e, lk::P0, index::MARTHA_JONES),
        lk::obj(&e, lk::P0, grizzly_bears()),
    ];
    (e, options, both)
}

/// "Whenever you sacrifice a Clue, Martha Jones and up to one other target
/// creature can't be blocked this turn." She is no target herself; the
/// question can be answered with nobody, and she is unblockable either way.
#[test]
fn martha_and_one_other_creature_cant_be_blocked() {
    for with_the_bears in [true, false] {
        let (mut e, options, [martha, bears]) = clue_sacrificed(RULES_REVISION);
        assert!(options.contains(&bears) && !options.contains(&martha));
        let picked = if with_the_bears { vec![bears] } else { vec![] };
        lk::aim(&mut e, &picked, &[]);
        lk::settle(&mut e);
        assert!(keywords(&e, martha).contains(KeywordSet::UNBLOCKABLE));
        assert_eq!(
            keywords(&e, bears).contains(KeywordSet::UNBLOCKABLE),
            with_the_bears
        );
        pass_until(&mut e, |e| e.state().turn.active == lk::P1);
        assert!(!keywords(&e, martha).contains(KeywordSet::UNBLOCKABLE));
    }
}

/// Below rules revision 6 she could be her own "other" creature.
#[test]
fn martha_was_her_own_target_below_revision_6() {
    let (_, options, [martha, bears]) = clue_sacrificed(5);
    assert!(options.contains(&martha) && options.contains(&bears));
}

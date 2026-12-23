//! Return to the Ranks (M15 #29), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// Casts it for these cards of the graveyard, up to the next question or an
/// empty stack.
#[track_caller]
fn return_these(e: &mut Engine<RegistryLookup>, targets: &[ObjectId]) {
    lk::float(
        e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    lk::announce(
        e,
        lk::P0,
        index::RETURN_TO_THE_RANKS,
        0,
        u32::try_from(targets.len()).unwrap(),
        targets,
        &[],
    );
    pass_until(e, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
    });
}

/// Both creatures return as one event, in whichever order they are named: the
/// Warden sees the Bears enter and not itself (CR 603.6a). No answer differs
/// between the rules revisions.
#[test]
fn return_to_the_ranks_returns_two_creatures_that_see_each_other() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        for warden_first in [true, false] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[],
                &[],
                &[
                    index::RETURN_TO_THE_RANKS,
                    index::SOUL_WARDEN,
                    index::GRIZZLY_BEARS,
                ],
                &[],
            );
            let warden = lk::into_graveyard(&mut e, lk::P0, index::SOUL_WARDEN);
            let bears = lk::into_graveyard(&mut e, lk::P0, index::GRIZZLY_BEARS);
            let before = lk::life(&e, lk::P0);
            let targets = if warden_first {
                [warden, bears]
            } else {
                [bears, warden]
            };
            return_these(&mut e, &targets);
            lk::settle(&mut e);
            for id in [warden, bears] {
                assert_eq!(lk::zone_of(&e, id), Zone::Battlefield);
            }
            assert_eq!(
                lk::life(&e, lk::P0) - before,
                1,
                "revision {revision}, the Warden first: {warden_first}"
            );
        }
    }
}

/// Phantasmal Image may copy the Ogre that is there and not the Bears that
/// return with it, though they are named first (CR 614.12), in both rules
/// revisions.
#[test]
fn return_to_the_ranks_offers_no_copy_of_what_returns_with_it() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[gray_ogre()],
            &[
                index::RETURN_TO_THE_RANKS,
                index::PHANTASMAL_IMAGE,
                index::GRIZZLY_BEARS,
            ],
            &[],
        );
        let ogre = lk::obj(&e, lk::P1, gray_ogre());
        let image = lk::into_graveyard(&mut e, lk::P0, index::PHANTASMAL_IMAGE);
        let bears = lk::into_graveyard(&mut e, lk::P0, index::GRIZZLY_BEARS);
        return_these(&mut e, &[bears, image]);
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("what the Image copies, got {:?}", e.pending());
        };
        assert_eq!(options, [ogre], "revision {revision}");
        lk::aim(&mut e, &[ogre], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
        assert_eq!(pt(&e, image), (2, 2), "a Gray Ogre");
    }
}

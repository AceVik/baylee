//! `cards/creatures/mv_3/skyclave_apparition.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::{
    color::{Color, ColorSet},
    generated::{index, subtypes},
    preset::RULES_REVISION,
};

/// "Exile **up to one** target ... you don't control" against a board with
/// nothing on it to exile.
///
/// CR 603.3d removes a triggered ability that cannot be given a legal target.
/// The table's empty-optional policy also covers this minimum-zero case: the
/// empty answer is proved to have no effect, so the trigger leaves without an
/// empty resolution and without a meaningless question. The journal separates
/// that removal from a trigger that never fired or resolved normally.
///
/// The second board is what keeps the first honest. A filter that matched
/// nothing at all would pass the first half and read exactly the same, so
/// the same Apparition is put down against a creature it *can* exile and
/// the question has to appear.
#[test]
fn up_to_one_target_with_nothing_to_point_at_is_removed_without_a_question() {
    let p0 = PlayerId::new(0);
    let mut engine = a_skyclave_over(&[forest(), forest()]);
    pass_until(&mut engine, stack_is_empty);
    let source =
        on_battlefield(&engine, p0, skyclave_apparition()).expect("the Apparition entered");
    let trigger = engine
        .journal()
        .entries()
        .iter()
        .find_map(|entry| match entry.event {
            GameEvent::AbilityTriggered {
                object,
                source: from,
                ..
            } if from == source => Some(object),
            _ => None,
        })
        .expect("the Apparition's enters trigger");
    assert!(
        engine.journal().entries().iter().any(|entry| matches!(
            entry.event,
            GameEvent::StackObjectDidNotResolve { object } if object == trigger
        )),
        "the empty optional trigger was removed without resolving"
    );
    assert!(
        !engine.journal().entries().iter().any(|entry| matches!(
            entry.event,
            GameEvent::StackObjectResolved { object } if object == trigger
        )),
        "and it did not resolve as an empty ability"
    );

    let mut engine = a_skyclave_over(&[forest(), ondu_cleric()]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, min, .. } = engine.pending().clone() else {
        unreachable!("the loop above stopped on one")
    };
    assert_eq!(min, 0, "\"up to one\" may still decline");
    assert_eq!(
        options,
        vec![on_battlefield(&engine, PlayerId::new(1), ondu_cleric()).expect("their Cleric")],
        "their Cleric is the one thing it may point at"
    );
}

/// "Nonland, **nontoken** permanent": a token an opponent was given is no
/// target beside a card that is. Below rules revision 6 it was one.
#[test]
fn the_target_is_never_a_token() {
    let offers_the_token = |revision: u16| {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[forest(), ondu_cleric()],
            &[index::BEAST_WITHIN, skyclave_apparition()],
            &[],
        );
        lk::float(&mut e, lk::P0, &ManaColor::ALL.map(|color| (color, 5)));
        let land = lk::obj(&e, lk::P1, forest());
        lk::cast_at(&mut e, lk::P0, index::BEAST_WITHIN, &[land], &[]);
        let token = e
            .state()
            .battlefield_seen()
            .find(|&id| e.state().object(id).is_some_and(|o| o.token.is_some()))
            .expect("the land's controller got a Beast token");
        assert_eq!(e.state().object(token).unwrap().controller, lk::P1);

        cast_with_floating(&mut e, lk::P0, skyclave_apparition());
        let options = pass_until_targets(&mut e, lk::P0);
        assert!(
            options.contains(&lk::obj(&e, lk::P1, ondu_cleric())),
            "the opponent's nontoken creature is a target"
        );
        options.contains(&token)
    };
    assert!(!offers_the_token(6));
    assert!(offers_the_token(5), "a recorded game keeps its offer");
}

fn table(revision: u16, mine: &[CardIndex], theirs: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = lk::game_at(
        revision,
        SEED,
        mine,
        theirs,
        &[
            card_index("d90af00a-d322-4265-9954-7b1e80702e18"),
            index::LIGHTNING_BOLT,
            index::CLOUDSHIFT,
            index::DONATE,
        ],
        &[],
    );
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 8)));
    e
}

fn exile(e: &mut Engine<RegistryLookup>, targets: &[ObjectId]) -> ObjectId {
    cast_with_floating(e, P0, skyclave_apparition());
    for &target in targets {
        assert!(pass_until_targets(e, P0).contains(&target));
        lk::aim(e, &[target], &[]);
    }
    lk::settle(e);
    for &target in targets {
        assert_eq!(e.state().object(target).unwrap().zone, Zone::Exile);
    }
    lk::obj(e, P0, skyclave_apparition())
}

fn illusions(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<i16> {
    tokens_of(e, seat)
        .into_iter()
        .map(|id| {
            let token = e.state().object(id).unwrap();
            let chars = token.characteristics();
            assert_eq!((token.owner, token.controller), (seat, seat));
            assert!(chars.subtypes.contains(subtypes::creature::ILLUSION));
            assert_eq!(chars.colors, ColorSet::from_slice(&[Color::Blue]));
            assert_eq!(chars.power, chars.toughness);
            chars.power.unwrap()
        })
        .collect()
}

fn donate_bear(e: &mut Engine<RegistryLookup>) -> ObjectId {
    let bear = lk::obj(e, P0, index::GRIZZLY_BEARS);
    cast_with_floating(e, P0, index::DONATE);
    lk::aim_player(e, P1);
    lk::aim(e, &[bear], &[]);
    lk::settle(e);
    let stolen = e.state().object(bear).unwrap();
    assert_eq!((stolen.owner, stolen.controller), (P0, P1));
    bear
}

#[test]
fn the_donated_creatures_owner_gets_the_illusion() {
    let mut e = table(RULES_REVISION, &[index::GRIZZLY_BEARS], &[]);
    let bear = donate_bear(&mut e);
    let host = exile(&mut e, &[bear]);
    lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[host], &[]);
    assert_eq!(illusions(&e, P0), [2]);
    assert!(illusions(&e, P1).is_empty());
}

#[test]
fn only_cards_still_in_exile_count_at_resolution() {
    for while_waiting in [false, true] {
        let mut e = table(
            RULES_REVISION,
            &[index::VOID_ATTENDANT],
            &[index::GRIZZLY_BEARS],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let host = exile(&mut e, &[bear]);
        if while_waiting {
            cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
            lk::aim(&mut e, &[host], &[]);
            pass_until(&mut e, |e| {
                e.state().zones.contains(host, ZoneLocation::Graveyard(P0))
            });
            assert!(!stack_is_empty(&e));
        }
        activate(&mut e, P0, index::VOID_ATTENDANT, 0);
        lk::resolve_with(&mut e, &[bear]);
        assert!(e.state().zones.contains(bear, ZoneLocation::Graveyard(P1)));
        if !while_waiting {
            lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[host], &[]);
        }
        assert!(illusions(&e, P1).is_empty());
        assert_eq!(tokens_of(&e, P0).len(), 1, "just the Scion");
    }
}

#[test]
fn returning_to_exile_does_not_restore_the_link_or_its_owner() {
    let mut e = table(
        RULES_REVISION,
        &[
            index::PANHARMONICON,
            index::GRIZZLY_BEARS,
            index::VOID_ATTENDANT,
            index::TORMOD_S_CRYPT,
        ],
        &[index::GRAY_OGRE],
    );
    let bear = donate_bear(&mut e);
    let ogre = lk::obj(&e, P1, index::GRAY_OGRE);
    let host = exile(&mut e, &[bear, ogre]);
    let first = identity(&e, ogre);
    activate(&mut e, P0, index::VOID_ATTENDANT, 0);
    lk::resolve_with(&mut e, &[ogre]);
    assert!(e.state().zones.contains(ogre, ZoneLocation::Graveyard(P1)));
    lk::use_ability(&mut e, P0, index::TORMOD_S_CRYPT, 0, &[], &[P1]);
    assert!(e.state().zones.contains(ogre, ZoneLocation::Exile(P1)));
    assert_ne!(first, identity(&e, ogre));
    lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[host], &[]);
    assert!(illusions(&e, P1).is_empty());
    let mine = tokens_of(&e, P0);
    assert_eq!(mine.len(), 2, "one Scion and one Illusion");
    let token = e.state().object(mine[1]).unwrap();
    assert!(
        token
            .characteristics()
            .subtypes
            .contains(subtypes::creature::ILLUSION)
    );
    assert_eq!(pt(&e, mine[1]), (2, 2));
}

#[test]
fn a_returned_apparition_cannot_use_its_first_link_again() {
    for (revision, expected) in [(RULES_REVISION, vec![2]), (8, vec![2, 2])] {
        let mut e = table(revision, &[], &[index::GRIZZLY_BEARS]);
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let host = exile(&mut e, &[bear]);
        let first = identity(&e, host);
        lk::cast_at(&mut e, P0, index::CLOUDSHIFT, &[host], &[]);
        assert_ne!(first, identity(&e, host));
        assert_eq!(illusions(&e, P1), [2]);
        assert!(e.state().zones.contains(bear, ZoneLocation::Exile(P1)));
        lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[host], &[]);
        assert_eq!(illusions(&e, P1), expected);
    }
}

#[test]
fn two_entries_of_the_ability_sum_mana_values_once_per_owner() {
    for revision in [RULES_REVISION, 8] {
        for split in [false, true] {
            let mut e = if split {
                table(
                    revision,
                    &[index::PANHARMONICON, index::GRIZZLY_BEARS],
                    &[index::GRAY_OGRE],
                )
            } else {
                table(
                    revision,
                    &[index::PANHARMONICON],
                    &[index::GRIZZLY_BEARS, index::GRAY_OGRE],
                )
            };
            let bear = if split {
                donate_bear(&mut e)
            } else {
                lk::obj(&e, P1, index::GRIZZLY_BEARS)
            };
            let ogre = lk::obj(&e, P1, index::GRAY_OGRE);
            let host = exile(&mut e, &[bear, ogre]);
            lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[host], &[]);
            if revision == 8 {
                // In one exile zone the Ogre arrived first. With two
                // zones the old scan began at the Bears' owner.
                assert_eq!(
                    illusions(&e, if split { P0 } else { P1 }),
                    [if split { 2 } else { 3 }]
                );
                assert!(illusions(&e, if split { P1 } else { P0 }).is_empty());
            } else {
                assert_eq!(illusions(&e, P1), [5]);
                assert_eq!(illusions(&e, P0), if split { vec![5] } else { vec![] });
            }
        }
    }
}

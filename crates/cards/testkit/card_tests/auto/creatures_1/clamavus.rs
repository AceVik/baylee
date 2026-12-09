//! Clamavus doubles the size bonus from each friendly creature's own +1/+1 counters.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn size(engine: &Engine<RegistryLookup>, creature: ObjectId) -> (Option<i16>, Option<i16>) {
    let characteristics = engine.state().object(creature).unwrap().characteristics();
    (characteristics.power, characteristics.toughness)
}

#[test]
fn clamavus_uses_each_friendly_creatures_counters_until_it_loses_the_ability() {
    let clamavus = card_index("d772b16b-31db-48aa-8bb6-da32f45eebe4");
    let mut engine = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::RUNECLAW_BEAR],
        &[index::GRAY_OGRE],
        &[
            clamavus,
            index::TRAVEL_PREPARATIONS,
            index::TRAVEL_PREPARATIONS,
            index::TURN_TO_FROG,
            index::TURN_TO_FROG,
            index::CLOUDSHIFT,
        ],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
    let unmarked = lk::obj(&engine, lk::P0, index::RUNECLAW_BEAR);
    let opposing = lk::obj(&engine, lk::P1, index::GRAY_OGRE);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 9)]);
    lk::cast_at(&mut engine, lk::P0, clamavus, &[], &[]);
    let source = lk::obj(&engine, lk::P0, clamavus);
    for recipient in [bears, opposing] {
        lk::cast_at(
            &mut engine,
            lk::P0,
            index::TRAVEL_PREPARATIONS,
            &[source, recipient],
            &[],
        );
    }

    assert_eq!(size(&engine, source), (Some(7), Some(7)));
    assert_eq!(size(&engine, bears), (Some(4), Some(4)));
    assert_eq!(size(&engine, unmarked), (Some(2), Some(2)));
    assert_eq!(size(&engine, opposing), (Some(3), Some(3)));

    // A base-size setter on a recipient still leaves both bonuses in effect.
    // Removing the actual source's ability removes only its static bonus.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 4)]);
    lk::cast_at(&mut engine, lk::P0, index::TURN_TO_FROG, &[bears], &[]);
    assert_eq!(size(&engine, bears), (Some(3), Some(3)));
    lk::cast_at(&mut engine, lk::P0, index::TURN_TO_FROG, &[source], &[]);
    assert_eq!(size(&engine, source), (Some(3), Some(3)));
    assert_eq!(size(&engine, bears), (Some(2), Some(2)));
    reach_their_main_phase(&mut engine, lk::P1);
    assert_eq!(size(&engine, bears), (Some(4), Some(4)));

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let previous = identity(&engine, bears);
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut engine, lk::P0, index::CLOUDSHIFT, &[bears], &[]);
    let returned = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
    assert_ne!(identity(&engine, returned), previous);
    assert_eq!(counters_on(&engine, returned, CounterKind::P1P1), 0);
    assert_eq!(size(&engine, returned), (Some(2), Some(2)));
}

/// `COMPAT(rules_revision 1)`: below it each creature you control counted
/// the +1/+1 counters on Clamavus, not its own, as every record from before
/// the fix was played.
#[test]
fn below_revision_1_clamavus_counts_its_own_counters_for_every_creature() {
    let clamavus = card_index("d772b16b-31db-48aa-8bb6-da32f45eebe4");
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::RUNECLAW_BEAR],
        &[index::GRAY_OGRE],
        &[
            clamavus,
            index::TRAVEL_PREPARATIONS,
            index::TRAVEL_PREPARATIONS,
        ],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
    let unmarked = lk::obj(&engine, lk::P0, index::RUNECLAW_BEAR);
    let opposing = lk::obj(&engine, lk::P1, index::GRAY_OGRE);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 9)]);
    lk::cast_at(&mut engine, lk::P0, clamavus, &[], &[]);
    let source = lk::obj(&engine, lk::P0, clamavus);
    for recipient in [bears, opposing] {
        lk::cast_at(
            &mut engine,
            lk::P0,
            index::TRAVEL_PREPARATIONS,
            &[source, recipient],
            &[],
        );
    }

    // Clamavus holds two counters, so the unmarked 2/2 is a 4/4.
    assert_eq!(counters_on(&engine, source, CounterKind::P1P1), 2);
    assert_eq!(size(&engine, unmarked), (Some(4), Some(4)));
}

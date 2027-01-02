//! `crates/cards/sets/1997/src/tmp/living_death.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn living_death() -> CardIndex {
    card_index("9e6a3df4-67a3-452e-a6ef-f04dbadb21ef")
}

#[test]
fn clone_cannot_copy_another_returning_creature() {
    use legends_kit::{self as lk, P0, P1};
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[living_death(), index::GRIZZLY_BEARS],
        &[index::CLONE],
    );
    hand_to_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    hand_to_graveyard(&mut e, P1, index::CLONE);
    lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    lk::cast_at(&mut e, P0, living_death(), &[], &[]);
    assert!(on_battlefield(&e, P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&e, P1, index::CLONE).is_some());
}

/// Living Death ({3}{B}{B}) exiles all creature cards from every graveyard,
/// sacrifices all creatures on the battlefield, then returns only the cards
/// exiled this way to the battlefield under their owners' control.
#[test]
fn living_death_swaps_graveyard_creatures_with_battlefield_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4019, forest())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
                sol_ring(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .hand(
            0,
            &[living_death(), wild_elephant(), plains(), index::WIND_DRAKE],
        )
        .hand(1, &[fangren_hunter(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_gy_elephant = hand_to_graveyard(&mut engine, p0, wild_elephant());
    let _p0_gy_plains = hand_to_graveyard(&mut engine, p0, plains());
    let p1_gy_hunter = hand_to_graveyard(&mut engine, p1, fangren_hunter());
    let _p1_gy_island = hand_to_graveyard(&mut engine, p1, island());
    let pre_exiled_drake = hand_to(&mut engine, p0, index::WIND_DRAKE, ZoneLocation::Exile(p0));
    let ring = on_battlefield(&engine, p0, sol_ring()).expect("P0 Sol Ring");

    cast_from_hand(&mut engine, p0, living_death());
    pass_until(&mut engine, |e| at_rest(e, p0));

    // Battlefield creatures were sacrificed to their owners' graveyards.
    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p1, index::HILL_GIANT).is_none());
    assert!(in_graveyard(&engine, p1, index::HILL_GIANT).is_some());

    // Noncreature permanent stays on the battlefield.
    assert_eq!(on_battlefield(&engine, p0, sol_ring()), Some(ring));

    // Graveyard creature cards returned under their owners' control.
    assert_eq!(
        on_battlefield(&engine, p0, wild_elephant()),
        Some(p0_gy_elephant)
    );
    assert_eq!(
        on_battlefield(&engine, p1, fangren_hunter()),
        Some(p1_gy_hunter)
    );

    // Noncreature graveyard cards stayed in graveyards; pre-exiled creature stayed exiled.
    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p1, island()).is_some());
    assert_eq!(
        engine.state().object(pre_exiled_drake).map(|o| o.zone),
        Some(Zone::Exile),
        "creatures already in exile before Living Death do not return"
    );
    assert!(in_graveyard(&engine, p0, living_death()).is_some());
}

/// The creatures that come back were not on the battlefield as the others were
/// sacrificed, so they don't see them die (CR 603.10a). Blood Artist, who was
/// there and goes with them, sees every one.
///
/// `COMPAT(rules_revision 10)`: in an older game the returned one saw them too.
#[test]
fn a_returned_blood_artist_sees_none_of_the_sacrificed_die() {
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::generated::index;
    use kit::{P0, P1};

    for (revision, lost) in [(baylee_core::preset::RULES_REVISION, 0), (9, 2)] {
        let mut e = kit::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS],
            &[index::GRIZZLY_BEARS],
            &[index::LIVING_DEATH, index::BLOOD_ARTIST],
            &[],
        );
        let artist = kit::into_graveyard(&mut e, P0, index::BLOOD_ARTIST);
        kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        cast_with_floating(&mut e, P0, index::LIVING_DEATH);
        for _ in 0..8 {
            match e.pending() {
                Pending::ChooseTargets { .. } => kit::aim(&mut e, &[], &[P1]),
                _ if stack_is_empty(&e) => break,
                _ => kit::pass_once(&mut e),
            }
        }
        assert_eq!(kit::zone_of(&e, artist), Zone::Battlefield);
        assert_eq!(kit::life(&e, P1), 20 - lost, "revision {revision}");
    }
}

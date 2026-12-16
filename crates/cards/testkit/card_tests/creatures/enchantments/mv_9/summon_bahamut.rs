//! `cards/creatures/enchantments/mv_9/summon_bahamut.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn summon_bahamut() -> CardIndex {
    card_index("fe9f6825-597b-4d80-ab7c-f4ee4e824b6f")
}

fn hand_size(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Hand(seat)).len()
}

/// Passes until the chapter ability asks for its target, and returns the
/// object options.
#[track_caller]
fn chapter_targets(e: &mut Engine<RegistryLookup>) -> Vec<ObjectId> {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets { options, min, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(min, 0, "up to one");
    options
}

/// "I, II — Destroy up to one target nonland permanent." "III — Draw two
/// cards." Cast for {9}; chapter I takes their Bears, chapter II is
/// declined, chapter III draws two.
#[test]
fn summon_bahamut_destroys_twice_up_to_one_nonland_permanent_then_draws_two() {
    let mut e = lk::game(
        SEED,
        &[forest()],
        &[index::GRIZZLY_BEARS, index::MILLSTONE, forest()],
        &[summon_bahamut()],
        &[],
    );
    let their_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let their_millstone = lk::obj(&e, lk::P1, index::MILLSTONE);
    let their_forest = lk::obj(&e, lk::P1, forest());
    let our_forest = lk::obj(&e, lk::P0, forest());
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 9)]);
    cast_with_floating(&mut e, lk::P0, summon_bahamut());
    let options = chapter_targets(&mut e);
    let bahamut = lk::obj(&e, lk::P0, summon_bahamut());
    assert_eq!(counters_on(&e, bahamut, CounterKind::Lore), 1);
    assert!(options.contains(&their_bears) && options.contains(&their_millstone));
    assert!(
        options.contains(&bahamut),
        "any nonland permanent, ours too"
    );
    assert!(
        !options.contains(&their_forest) && !options.contains(&our_forest),
        "nonland: {options:?}"
    );
    lk::aim(&mut e, &[their_bears], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, index::GRIZZLY_BEARS).is_some());

    // Chapter II, declined: nothing is destroyed.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| e.state().turn.active == lk::P0);
    chapter_targets(&mut e);
    assert_eq!(counters_on(&e, bahamut, CounterKind::Lore), 2);
    lk::aim(&mut e, &[], &[]);
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P1, index::MILLSTONE).is_some());

    // Chapter III draws two.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let before = hand_size(&e, lk::P0);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, bahamut, CounterKind::Lore), 3);
    assert_eq!(hand_size(&e, lk::P0), before + 2, "two cards");
    assert!(on_battlefield(&e, lk::P0, summon_bahamut()).is_some());
}

/// "IV — Mega Flare — This creature deals damage equal to the total mana
/// value of other permanents you control to each opponent." At a table of
/// three: Millstone (2) and Bonesplitter (1) are ours and count; Bahamut
/// itself does not, nor their Shivan Dragon. Both opponents take 3, and the
/// Saga is sacrificed after its last chapter (CR 714.4).
#[test]
fn summon_bahamut_mega_flare_hits_each_opponent_for_your_other_permanents() {
    let (p0, p1, p2) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(
            0,
            &[
                summon_bahamut(),
                index::MILLSTONE,
                index::BONESPLITTER,
                forest(),
            ],
        )
        .battlefield(1, &[index::SHIVAN_DRAGON])
        .start();
    keep_mulligans(&mut e);
    let bahamut = lk::obj(&e, p0, summon_bahamut());
    // It entered with its first lore counter; chapter I asks before the
    // first main phase, and is declined.
    chapter_targets(&mut e);
    assert_eq!(counters_on(&e, bahamut, CounterKind::Lore), 1);
    assert_ne!(e.state().turn.phase, Phase::FirstMain);
    lk::aim(&mut e, &[], &[]);
    e.dev_state_mut(p0)
        .unwrap()
        .object_mut(bahamut)
        .unwrap()
        .counters
        .set(CounterKind::Lore, 3);
    e.refresh_offer();
    reach_their_main_phase(&mut e, p0);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, p1), 20 - 3);
    assert_eq!(lk::life(&e, p2), 20 - 3);
    assert_eq!(lk::life(&e, p0), 20, "not us");
    assert!(
        on_battlefield(&e, p0, summon_bahamut()).is_none()
            && in_graveyard(&e, p0, summon_bahamut()).is_some(),
        "sacrificed after IV"
    );
}

//! `cards/enchantments/mv_5/skeletal_swarming.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn drudge_skeletons() -> CardIndex {
    index::DRUDGE_SKELETONS
}

/// Skeletal Swarming, `skeletons` Drudge Skeletons and the Bears against one
/// more Skeleton, at the rules of `revision`.
fn board(revision: u16, skeletons: usize) -> Engine<RegistryLookup> {
    let mut mine = vec![index::SKELETAL_SWARMING, grizzly_bears()];
    mine.extend(vec![drudge_skeletons(); skeletons]);
    lk::game_at(
        revision,
        SEED,
        &mine,
        &[drudge_skeletons()],
        &[lightning_bolt()],
        &[],
    )
}

/// The powers of `seat`'s Drudge Skeletons.
fn powers(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<Option<i16>> {
    all_on_battlefield(e, seat, drudge_skeletons())
        .into_iter()
        .map(|id| power_of(e, id))
        .collect()
}

/// "Each Skeleton you control … gets +X/+0, where X is the number of other
/// Skeletons you control": a Skeleton does not count itself, and neither the
/// Bears nor the opponent's Skeleton are counted or grown.
#[test]
fn each_skeleton_counts_the_other_skeletons_and_not_itself() {
    for (skeletons, power) in [(1, 1), (2, 2), (3, 3)] {
        let e = board(RULES_REVISION, skeletons);
        assert_eq!(powers(&e, lk::P0), vec![Some(power); skeletons]);
        assert_eq!(powers(&e, lk::P1), [Some(1)]);
        let bears = lk::obj(&e, lk::P0, grizzly_bears());
        assert_eq!(power_of(&e, bears), Some(2));
    }
}

/// "… has trample, attacks each combat if able": the Skeletons must be among
/// the attackers, the Bears need not.
#[test]
fn the_skeletons_have_trample_and_must_attack() {
    let mut e = board(RULES_REVISION, 2);
    let skeletons = all_on_battlefield(&e, lk::P0, drudge_skeletons());
    for id in &skeletons {
        assert!(keywords(&e, *id).contains(KeywordSet::TRAMPLE));
    }
    let _ = lk::attackers_offered(&mut e);
    assert!(
        e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err()
    );
    let _ = lk::declare(&mut e, &skeletons);
}

/// "At the beginning of your end step, create a tapped 1/1 black Skeleton
/// creature token. If a creature died this turn, create two of those tokens
/// instead." The tokens are Skeletons, so every Skeleton grows with them.
#[test]
fn the_end_step_brings_one_tapped_skeleton_or_two_after_a_death() {
    for (a_death, tokens) in [(false, 1), (true, 2)] {
        let mut e = board(RULES_REVISION, 1);
        if a_death {
            let bears = lk::obj(&e, lk::P0, grizzly_bears());
            lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
            lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[bears], &[]);
        }
        let drudge = lk::obj(&e, lk::P0, drudge_skeletons());
        let _ = lk::attack(&mut e, &[drudge]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        lk::block(&mut e, &[]);
        pass_until(&mut e, |e| !tokens_of(e, lk::P0).is_empty());
        let made = tokens_of(&e, lk::P0);
        assert_eq!(made.len(), tokens);
        for id in &made {
            assert!(lk::tapped(&e, *id));
            assert_eq!(power_of(&e, *id), Some(1 + i16::try_from(tokens).unwrap()));
        }
    }
}

/// Below rules revision 6 the count was made from the enchantment, which is
/// no Skeleton, so every Skeleton counted itself.
#[test]
fn each_skeleton_counted_itself_below_revision_6() {
    let e = board(5, 2);
    assert_eq!(powers(&e, lk::P0), [Some(3), Some(3)]);
}

//! `enchantments/mv_3/pia_s_revolution.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn pia_s_revolution() -> CardIndex {
    card_index("edce515d-828e-49ae-8651-6d14f7470a62")
}
use baylee_core::types::TypeSet;

/// Player 0's Sol Ring dies under Pia's Revolution, and the question stands
/// with the opponent it targeted.
fn ring_dies() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_now(
        SEED,
        &[pia_s_revolution(), index::SOL_RING],
        &[],
        &[index::SHATTER],
        &[],
    );
    let ring = lk::obj(&e, P0, index::SOL_RING);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, index::SHATTER);
    lk::aim(&mut e, &[ring], &[]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    // One opponent is the only target, chosen or not.
    if matches!(e.pending(), Pending::ChoosePlayer { .. }) {
        lk::aim_player(&mut e, P1);
    } else if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        lk::aim(&mut e, &[], &[P1]);
    }
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);
    (e, ring)
}

/// "Whenever a nontoken artifact is put into your graveyard from the
/// battlefield, return that card to your hand unless target opponent has Pia's
/// Revolution deal 3 damage to them."
#[test]
fn pia_s_revolution_returns_the_artifact_or_deals_three_damage() {
    for takes_it in [true, false] {
        let (mut e, ring) = ring_dies();
        let Pending::YesNo { player, .. } = e.pending().clone() else {
            panic!("the opponent was to be asked, got {:?}", e.pending());
        };
        assert_eq!(player, P1);
        e.apply(P1, PlayerAction::YesNo(takes_it)).unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P1), if takes_it { 17 } else { 20 });
        assert_eq!(lk::life(&e, P0), 20);
        assert_eq!(
            lk::zone_of(&e, ring),
            if takes_it {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
    }
}

/// "a nontoken artifact … your graveyard": the opponent's artifact, and your
/// creature that is no artifact, ask nobody.
#[test]
fn pia_s_revolution_watches_your_artifacts_only() {
    let mut e = lk::game_now(
        SEED,
        &[pia_s_revolution(), index::GRIZZLY_BEARS],
        &[index::SOL_RING],
        &[],
        &[],
    );
    let theirs = lk::obj(&e, P1, index::SOL_RING);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    for id in [theirs, bears] {
        assert_eq!(
            e.state()
                .object(id)
                .unwrap()
                .characteristics()
                .types
                .contains(TypeSet::ARTIFACT),
            id == theirs
        );
        kill(&mut e, id);
        assert!(
            e.state().zones.list(ZoneLocation::Stack).is_empty(),
            "nothing triggered"
        );
        assert_eq!(lk::zone_of(&e, id), Zone::Graveyard);
    }
}

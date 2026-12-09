//! `sets/2013/src/gtc/simic_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn simic_charm() -> CardIndex {
    card_index("c767aa2e-0a95-401f-8e36-d90a87648eab")
}

/// Simic Charm (`c767aa2e-0a95-401f-8e36-d90a87648eab`) — {G}{U} Instant:
/// Choose one — Target creature gets +3/+3 until end of turn; or permanents you control gain
/// hexproof until end of turn; or return target creature to its owner's hand.
#[test]
fn simic_charm_mode_0_pumps_mode_1_grants_hexproof_and_mode_2_bounces() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SOL_RING],
        &[index::HILL_GIANT],
        &[simic_charm(), simic_charm(), simic_charm()],
        &[index::SHOCK],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let ring = lk::obj(&e, P0, index::SOL_RING);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Mode 0: +3/+3 until end of turn.
    lk::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, simic_charm(), 0, 0, &[bears], &[]);
    let c = e.state().object(bears).unwrap().characteristics();
    assert_eq!((c.power, c.toughness), (Some(5), Some(5)));

    // Mode 1: permanents you control gain hexproof until end of turn.
    lk::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, simic_charm(), 1, 0, &[], &[]);
    assert!(
        e.state()
            .object(ring)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::HEXPROOF)
    );
    lk::pass_once(&mut e);
    lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, index::SHOCK);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Shock target choice");
    };
    assert!(!options.contains(&bears), "hexproof protects P0's creature");
    lk::aim(&mut e, &[], &[P0]);
    lk::settle(&mut e);

    // Mode 2: return target creature to its owner's hand.
    lk::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, simic_charm(), 2, 0, &[giant], &[]);
    assert_eq!(lk::zone_of(&e, giant), Zone::Hand);
}

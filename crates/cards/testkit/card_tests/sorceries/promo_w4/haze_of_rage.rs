//! `cards/sorceries/promo_w4/haze_of_rage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "f17d0fb8-c157-43b8-be26-f5ba4c6aed14"
fn haze_of_rage() -> CardIndex {
    card_index("f17d0fb8-c157-43b8-be26-f5ba4c6aed14")
}

/// `Haze of Rage` (`{1}{R}`, Buyback `{2}`, Storm): each resolving copy gives
/// creatures you control `+1/+0` until end of turn, and paying buyback returns
/// only the original card to your hand (not storm copies).
#[test]
fn haze_of_rage_combines_storm_and_buyback_for_your_creatures_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[index::ORNITHOPTER, index::ORNITHOPTER, haze_of_rage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let their_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // Cast two {0} spells before Haze of Rage -> storm count 2.
    for _ in 0..2 {
        cast_with_floating(&mut engine, p0, index::ORNITHOPTER);
        pass_until(&mut engine, stack_is_empty);
    }

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, haze_of_rage());
    answer_buyback(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        pt(&engine, my_bears),
        (5, 2),
        "original + 2 storm copies gave +3/+0"
    );
    assert_eq!(
        pt(&engine, their_bears),
        (2, 2),
        "opponent's creatures unaffected"
    );
    assert_bought_back(&engine, p0, haze_of_rage());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        1,
        "only the original Haze of Rage returned to hand, not its copies"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        pt(&engine, my_bears),
        (2, 2),
        "+3/+0 wore off at end of turn"
    );
}

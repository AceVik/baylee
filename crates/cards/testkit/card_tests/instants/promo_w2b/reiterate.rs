//! `cards/instants/promo_w2b/reiterate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn reiterate() -> CardIndex {
    card_index("38394ee3-6726-4f91-bc25-36bce0c6aab9")
}

#[test]
fn reiterate_with_buyback_copies_instant_allows_retarget_and_returns_to_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[lightning_bolt(), grizzly_bears(), reiterate()],
        &[],
    );
    let giant = lk::obj(&engine, lk::P1, index::HILL_GIANT);

    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Green, 2), (ManaColor::Red, 7)],
    );
    cast_with_floating(&mut engine, lk::P0, grizzly_bears());
    cast_with_floating(&mut engine, lk::P0, lightning_bolt());
    lk::aim(&mut engine, &[], &[lk::P1]);
    let creature_spell = on_stack(&engine, grizzly_bears()).unwrap();
    let bolt_spell = on_stack(&engine, lightning_bolt()).unwrap();

    cast_with_floating(&mut engine, lk::P0, reiterate());
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::YesNo {
                prompt: YesNoPrompt::Buyback { .. },
                ..
            } => lk::yes_no(&mut engine, true),
            Pending::ChooseTargets { options, .. } => {
                assert!(options.contains(&bolt_spell));
                assert!(
                    !options.contains(&creature_spell),
                    "creature spell cannot be targeted"
                );
                lk::aim(&mut engine, &[bolt_spell], &[]);
            }
            _ => break,
        }
    }

    // Resolve Reiterate copy creation + redirect the copy onto Hill Giant.
    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::YesNo { .. } => lk::yes_no(&mut engine, true),
            Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[giant], &[]),
            _ => break,
        }
    }

    assert!(in_graveyard(&engine, lk::P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::life(&engine, lk::P1), 17, "original Bolt still hit P1");
    assert!(in_hand(&engine, lk::P0, reiterate()).is_some());
}

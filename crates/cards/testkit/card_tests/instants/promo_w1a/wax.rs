//! `cards/sets/2000/src/inv/wax.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "4744b086-fea2-4992-bfef-68c58cdf9cf0"
fn wax() -> CardIndex {
    card_index("4744b086-fea2-4992-bfef-68c58cdf9cf0")
}

/// `Wax` ({G}): target creature gets +2/+2 until end of turn.
#[test]
fn wax_pumps_target_creature_until_eot() {
    let mut engine = lk::game(SEED, &[index::GRIZZLY_BEARS], &[], &[wax()], &[]);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut engine, P0, wax());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(0)))
            .expect("Wax (face 0) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 4));
    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2), "+2/+2 wears off at end of turn");
}

/// `Wane` ({W}): destroys target enchantment and ignores nonenchantment permanents.
#[test]
fn wane_destroys_target_enchantment_only() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GLORIOUS_ANTHEM, index::SOL_RING],
        &[wax()],
        &[],
    );
    let anthem = lk::obj(&engine, P1, index::GLORIOUS_ANTHEM);
    let ring = lk::obj(&engine, P1, index::SOL_RING);

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, wax());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(1)))
            .expect("Wane (face 1) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected enchantment target prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![anthem]);
    assert!(!options.contains(&ring));
    lk::aim(&mut engine, &[anthem], &[]);
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, P1, index::GLORIOUS_ANTHEM).is_some());
    assert!(on_battlefield(&engine, P1, index::SOL_RING).is_some());
}

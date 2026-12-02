#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{BEHOLD_THE_BEYOND, GRIZZLY_BEARS};

#[test]
fn behold_the_beyond_discards_hand_and_mandates_finding_three_cards_cr701_23d() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .hand(0, &[BEHOLD_THE_BEYOND, GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, BEHOLD_THE_BEYOND);
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::ChooseCards {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected search ChooseCards prompt, got {:?}",
            engine.pending()
        );
    };
    // CR 701.23d: quantity-only search ("three cards") cannot settle for fewer.
    assert_eq!(min, 3);
    assert_eq!(max, 3);
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: options[..2].to_vec(),
                }
            )
            .is_err()
    );
    let picked = options[..3].to_vec();
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: picked })
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert!(in_graveyard(&engine, p0, GRIZZLY_BEARS).is_some());
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 3);
}

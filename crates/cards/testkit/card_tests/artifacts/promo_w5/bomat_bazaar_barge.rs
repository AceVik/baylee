//! `cards/artifacts/.../bomat_bazaar_barge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bomat_bazaar_barge() -> CardIndex {
    card_index("c46a7dc0-88d7-4fbe-8d63-a40688bb5861")
}

/// Enters and draws a card, and Crew 3 turns it into a 5/5 artifact creature
/// until end of turn.
#[test]
fn bomat_bazaar_barge_draws_on_etb_and_crews_three_as_five_five() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[hill_giant(), plains(), plains(), plains(), plains()])
        .hand(0, &[bomat_bazaar_barge()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, bomat_bazaar_barge());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    let barge = on_battlefield(&engine, p0, bomat_bazaar_barge()).expect("Barge on board");
    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");
    assert!(!types(&engine, barge).contains(TypeSet::CREATURE));

    activate(&mut engine, p0, bomat_bazaar_barge(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, giant));
    assert!(types(&engine, barge).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, barge), (5, 5));

    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, barge).contains(TypeSet::CREATURE));
}

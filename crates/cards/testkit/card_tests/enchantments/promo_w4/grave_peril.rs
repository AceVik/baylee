//! Behavioral test for `cards/enchantments/mv_2/grave_peril.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn grave_peril() -> CardIndex {
    card_index("f5a74cee-6b17-4ed4-bc05-94fac53f87d7")
}

#[test]
fn grave_peril_ignores_black_creatures_and_sacrifices_itself_to_destroy_nonblack_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[grave_peril()])
        .battlefield(1, &[swamp(), swamp(), swamp(), forest(), forest()])
        .hand(1, &[dauthi_marauder(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    next_turn_main(&mut engine, p1);

    // 1. Black creature (Dauthi Marauder) enters: Grave Peril does NOT trigger.
    cast_from_hand(&mut engine, p1, dauthi_marauder());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, grave_peril()).is_some());
    assert!(on_battlefield(&engine, p1, dauthi_marauder()).is_some());

    // 2. Nonblack creature (Grizzly Bears) enters: Grave Peril sacrifices self & destroys Bears.
    cast_from_hand(&mut engine, p1, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_graveyard(&engine, p0, grave_peril()).is_some(),
        "Grave Peril sacrificed itself"
    );
    assert!(
        in_graveyard(&engine, p1, grizzly_bears()).is_some(),
        "nonblack entering creature was destroyed"
    );
}

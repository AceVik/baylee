//! `crates/cards/sets/2008/src/mor/vengeful_firebrand.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn vengeful_firebrand() -> CardIndex {
    card_index("920e21c4-0116-416e-a375-bb887cb7b44a")
}

fn ashenmoor_gouger() -> CardIndex {
    card_index("eaedc09f-43b8-42db-a645-0ac3baf1de12")
}

#[test]
fn vengeful_firebrand_gains_haste_from_graveyard_warrior_and_breathes_fire() {
    let (mut e, p0, _p1) =
        cr_start(Duel::new(SEED, mountain()).hand(0, &[vengeful_firebrand(), ashenmoor_gouger()]));
    float_all_mana(&mut e, p0, 6);
    cast_with_floating(&mut e, p0, vengeful_firebrand());
    pass_until(&mut e, stack_is_empty);

    let brand = on_battlefield(&e, p0, vengeful_firebrand()).expect("Firebrand");
    assert!(!keywords(&e, brand).contains(KeywordSet::HASTE));

    let _ = hand_to_graveyard(&mut e, p0, ashenmoor_gouger());
    assert!(keywords(&e, brand).contains(KeywordSet::HASTE));

    activate(&mut e, p0, vengeful_firebrand(), 0);
    pass_until(&mut e, stack_is_empty);
    activate(&mut e, p0, vengeful_firebrand(), 0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, brand), (7, 2));
}

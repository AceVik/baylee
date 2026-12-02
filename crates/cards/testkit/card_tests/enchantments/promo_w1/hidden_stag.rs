//! `cards/1998/src/usg/hidden_stag.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hidden_stag() -> CardIndex {
    card_index("70c32155-dc07-45cb-bceb-e19d3ebc915d")
}

/// `Hidden Stag` ({1}{G}, Enchantment):
/// Opponent playing a land turns it from enchantment into a 3/2 Elk Beast
/// creature; you playing a land while it is a creature turns it back into an
/// enchantment.
#[test]
fn hidden_stag_toggles_between_enchantment_and_elk_beast_on_land_plays() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[hidden_stag()])
        .hand(0, &[forest(), mountain()])
        .hand(1, &[forest(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let stag = on_battlefield(&engine, p0, hidden_stag()).unwrap();
    assert_eq!(types(&engine, stag), TypeSet::ENCHANTMENT);

    // P0 plays Forest while Stag is an enchantment -> does nothing, stays enchantment.
    play_land(&mut engine, p0, forest());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(types(&engine, stag), TypeSet::ENCHANTMENT);

    // P1 plays Forest -> Stag becomes a 3/2 creature (no longer an enchantment).
    reach_their_main_phase(&mut engine, p1);
    play_land(&mut engine, p1, forest());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(types(&engine, stag), TypeSet::CREATURE);
    assert_eq!(pt(&engine, stag), (3, 2));

    // P0 plays Mountain while Stag is a creature -> reverts to enchantment.
    reach_their_main_phase(&mut engine, p0);
    play_land(&mut engine, p0, mountain());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(types(&engine, stag), TypeSet::ENCHANTMENT);
    assert_eq!(power_of(&engine, stag), None);

    // P1 plays Mountain -> flips back to a 3/2 creature again.
    reach_their_main_phase(&mut engine, p1);
    play_land(&mut engine, p1, mountain());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(types(&engine, stag), TypeSet::CREATURE);
    assert_eq!(pt(&engine, stag), (3, 2));
}

//! `crates/cards/sets/2007/src/lrw/benthicore.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn benthicore() -> CardIndex {
    card_index("68eb3566-c74d-42a6-89a6-b468677fc485")
}

#[test]
fn benthicore_creates_merfolk_and_taps_two_to_untap_with_shroud() {
    let (mut e, p0, p1) = cr_start(Duel::new(SEED, island()).hand(0, &[benthicore()]));
    float_all_mana(&mut e, p0, 7);
    cast_with_floating(&mut e, p0, benthicore());
    pass_until(&mut e, stack_is_empty);
    let creature = on_battlefield(&e, p0, benthicore()).expect("Benthicore");
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 2);
    assert_eq!(pt(&e, tokens[0]), (1, 1));

    cross_turn(&mut e, p0, p1);
    e.dev_state_mut(p0).unwrap().set_tapped(creature, true);
    e.refresh_offer();
    assert!(is_tapped(&e, creature));

    activate(&mut e, p0, benthicore(), 1);
    choose_objects(&mut e, p0, vec![tokens[0], tokens[1]]);
    pass_until(&mut e, stack_is_empty);
    assert!(!is_tapped(&e, creature));
    assert!(is_tapped(&e, tokens[0]));
    assert!(is_tapped(&e, tokens[1]));
    assert!(keywords(&e, creature).contains(KeywordSet::SHROUD));
}

//! `crates/cards/sets/2007/src/lrw/cloudgoat_ranger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cloudgoat_ranger() -> CardIndex {
    card_index("e1c13a19-46cd-474b-a46b-a483be6b91bb")
}

#[test]
fn cloudgoat_ranger_creates_three_kithkin_and_taps_them_for_flight() {
    let (mut e, p0, p1) = cr_start(Duel::new(SEED, plains()).hand(0, &[cloudgoat_ranger()]));
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, cloudgoat_ranger());
    pass_until(&mut e, stack_is_empty);

    let ranger = on_battlefield(&e, p0, cloudgoat_ranger()).expect("Ranger");
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 3);
    assert_eq!(pt(&e, ranger), (3, 3));

    activate(&mut e, p0, cloudgoat_ranger(), 1);
    choose_objects(&mut e, p0, vec![tokens[0], tokens[1], tokens[2]]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ranger), (5, 3));
    assert!(keywords(&e, ranger).contains(KeywordSet::FLYING));
    assert!(tokens.iter().all(|&t| is_tapped(&e, t)));

    cross_turn(&mut e, p0, p1);
    assert_eq!(pt(&e, ranger), (3, 3));
    assert!(!keywords(&e, ranger).contains(KeywordSet::FLYING));
}

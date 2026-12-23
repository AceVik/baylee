//! `cards/creatures/mv_3/jill_shiva_s_dominant.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn jill_returns_another_permanent_and_shiva_slips_a_creature_through() {
    let card = index::JILL_SHIVA_S_DOMINANT;
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[card],
        &[],
    );
    let id = in_hand(&e, P0, card).unwrap();
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options, min: 0, ..
    } = e.pending().clone()
    else {
        panic!("{:?}", e.pending())
    };
    assert!(!options.contains(&id), "one other permanent");
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Hand);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    activate(&mut e, P0, card, 1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, id), (4, 5));
    assert!(keywords(&e, bears).contains(KeywordSet::UNBLOCKABLE));
}

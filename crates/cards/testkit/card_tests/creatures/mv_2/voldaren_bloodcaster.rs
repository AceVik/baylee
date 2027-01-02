//! `voldaren_bloodcaster.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The fifth Blood token turns it. Then, in each of your combats, one Blood
/// token may become a Bat; with none chosen nothing changes, the Summoner
/// least of all.
#[test]
fn five_blood_tokens_turn_it() {
    let caster = card_index("a720f3d3-c2d7-4e50-8cc6-600120380e9c");
    let bears = index::GRIZZLY_BEARS;
    let board = [caster, bears, bears, bears, bears, bears];
    let mut e = lk::game_now(SEED, &board, &[], &[index::MURDER; 5], &[]);
    let id = lk::obj(&e, P0, caster);
    for dead in 1..=5 {
        assert_eq!(pt(&e, id), (2, 1));
        let victim = lk::obj(&e, P0, bears);
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        lk::cast_at(&mut e, P0, index::MURDER, &[victim], &[]);
        assert_eq!(lk::token_names(&e, P0), vec!["Blood"; dead]);
    }
    assert_eq!(pt(&e, id), (3, 3));
    let blood = |e: &Engine<RegistryLookup>| {
        e.state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .find(|id| e.state().object(*id).is_some_and(|o| o.card.is_none()))
            .expect("a Blood token")
    };
    let asks = |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::ChooseTargets { .. });
    pass_until(&mut e, asks);
    lk::decline_optional_target(&mut e);
    lk::settle(&mut e);
    assert_eq!(pt(&e, id), (3, 3));
    lk::next_main(&mut e, P1);
    lk::next_main(&mut e, P0);
    let bat = blood(&e);
    pass_until(&mut e, asks);
    lk::aim(&mut e, &[bat], &[]);
    lk::settle(&mut e);
    assert_eq!((pt(&e, bat), pt(&e, id)), ((2, 2), (3, 3)));
    assert!(lk::attackers_offered(&mut e).contains(&bat));
}

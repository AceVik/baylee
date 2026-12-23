//! `cards/sorceries/mv_5/slimefoot_s_survey.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The two lands it finds count for X.
#[test]
fn the_lands_it_finds_count_for_the_look() {
    let card = index::SLIMEFOOT_S_SURVEY;
    let mut e = kit::game_now(SEED, &[], &[], &[card, index::ISLAND, index::SWAMP], &[]);
    let lands = [index::ISLAND, index::SWAMP].map(|c| kit::put_on_top(&mut e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, card);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let mut looked = None;
    while !stack_is_empty(&e) {
        if let Pending::ChooseCards { options, .. } = e.pending().clone()
            && lands
                .iter()
                .all(|l| kit::zone_of(&e, *l) == Zone::Battlefield)
        {
            looked = Some(options.len());
            kit::resolve_with(&mut e, &[options[0]]);
            break;
        }
        let Pending::ChooseCards { options, max, .. } = e.pending().clone() else {
            panic!("{:?}", e.pending())
        };
        let objects = lands
            .iter()
            .copied()
            .filter(|l| options.contains(l))
            .take(usize::from(max))
            .collect();
        e.apply(P0, PlayerAction::ChooseObjects { objects })
            .unwrap();
    }
    assert_eq!(looked, Some(2), "an Island and a Swamp");
    assert!(lands.iter().all(|l| is_tapped(&e, *l)));
}

//! `crates/cards/sets/2005/src/rav/hunted_dragon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

fn hunted_dragon() -> CardIndex {
    card_index("39a4416f-9b40-432e-aeb6-cc7bf519b37a")
}

/// Hunted Dragon ({3}{R}{R} 6/6 Dragon):
/// "Flying, haste."
/// "When this creature enters, target opponent creates three 2/2 white Knight
/// creature tokens with first strike."
#[test]
fn hunted_dragon_gives_opponent_three_first_strike_knights_and_attacks_immediately() {
    let mut e = lk::game(SEED, &[], &[], &[hunted_dragon()], &[]);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, hunted_dragon());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player_options, vec![lk::P1]);
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let knights: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P1
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::KNIGHT)
            })
        })
        .collect();
    assert_eq!(knights.len(), 3);
    for k in &knights {
        assert_eq!(pt(&e, *k), (2, 2));
        assert_eq!(
            e.state().object(*k).unwrap().characteristics().colors,
            ColorSet::of(Color::White)
        );
        assert!(keywords(&e, *k).contains(KeywordSet::FIRST_STRIKE));
    }

    // Haste + Flying: Dragon attacks the same turn and flies over the Knight tokens.
    let dragon = lk::obj(&e, lk::P0, hunted_dragon());
    let offer = lk::attack(&mut e, &[dragon]);
    assert!(!lk::may_block(&offer, knights[0], dragon));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14);
}

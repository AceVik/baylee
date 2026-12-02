//! `crates/cards/sets/2005/src/rav/hunted_lammasu.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

fn hunted_lammasu() -> CardIndex {
    card_index("a76667b5-2144-4395-a5c1-57cb3c29a99e")
}

/// Hunted Lammasu ({2}{W}{W} 5/5 Lammasu):
/// "Flying."
/// "When this creature enters, target opponent creates a 4/4 black Horror
/// creature token."
#[test]
fn hunted_lammasu_gives_opponent_4_4_horror_token_and_flies_over_it() {
    let mut e = lk::game(SEED, &[], &[], &[hunted_lammasu()], &[]);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, hunted_lammasu());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player_options, vec![lk::P1]);
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let horror = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P1
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::HORROR)
            })
        })
        .expect("4/4 black Horror token created for opponent");
    assert_eq!(pt(&e, horror), (4, 4));
    assert_eq!(
        e.state().object(horror).unwrap().characteristics().colors,
        ColorSet::of(Color::Black)
    );

    let lammasu = lk::obj(&e, lk::P0, hunted_lammasu());
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[lammasu]);
    assert!(!lk::may_block(&offer, horror, lammasu));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}

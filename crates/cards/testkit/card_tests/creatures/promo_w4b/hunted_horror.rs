//! `crates/cards/sets/2005/src/rav/hunted_horror.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn hunted_horror() -> CardIndex {
    card_index("3469463e-ed4d-44bb-81f3-42bbe09d34ad")
}

/// Hunted Horror ({B}{B} 7/7 Horror):
/// "Trample."
/// "When this creature enters, target opponent creates two 3/3 green Centaur
/// creature tokens with protection from black."
#[test]
fn hunted_horror_gives_opponent_two_pro_black_centaurs_and_tramples() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[hunted_horror(), index::UNHOLY_STRENGTH],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, hunted_horror());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let horror = lk::obj(&e, lk::P0, hunted_horror());
    let centaurs: Vec<ObjectId> = e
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
                        .contains(subtypes::creature::CENTAUR)
            })
        })
        .collect();
    assert_eq!(centaurs.len(), 2);
    for c in &centaurs {
        assert_eq!(pt(&e, *c), (3, 3));
        assert_eq!(
            e.state().object(*c).unwrap().characteristics().colors,
            ColorSet::of(Color::Green)
        );
    }

    // Black spell Unholy Strength cannot target Centaur tokens (protection from black).
    cast_with_floating(&mut e, lk::P0, index::UNHOLY_STRENGTH);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&horror));
    assert!(
        !options.contains(&centaurs[0]) && !options.contains(&centaurs[1]),
        "Centaur tokens have protection from black"
    );
    lk::aim(&mut e, &[horror], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, horror), (9, 8));

    // Next turn, 9/8 Trample blocked by 2/2 Bears deals 7 excess damage to P1.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[horror]);
    assert!(lk::may_block(&offer, bears, horror));
    lk::block(&mut e, &[(bears, horror)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 13);
}

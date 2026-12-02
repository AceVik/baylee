//! `crates/cards/sets/2005/src/rav/civic_wayfinder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn civic_wayfinder() -> CardIndex {
    card_index("b9e53414-c21f-4479-b8c1-8b36c3e6e006")
}

/// Civic Wayfinder ({2}{G} 2/2 Elf Druid Warrior):
/// "When this creature enters, you may search your library for a basic land
/// card, reveal it, put it into your hand, then shuffle."
#[test]
fn civic_wayfinder_tutors_basic_land_only_and_may_be_declined() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[civic_wayfinder(), index::TOLARIA_WEST, index::GRIZZLY_BEARS],
        &[],
    );
    let nonbasic = in_hand(&e, lk::P0, index::TOLARIA_WEST).unwrap();
    let bears = in_hand(&e, lk::P0, index::GRIZZLY_BEARS).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [nonbasic, bears] {
            state
                .move_object(
                    card,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
    }

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, civic_wayfinder());

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(!options.is_empty(), "basic Forests in library are offered");
    assert!(
        !options.contains(&nonbasic),
        "nonbasic land Tolaria West is excluded"
    );
    assert!(!options.contains(&bears), "creature card is excluded");
    let chosen = options[0];
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![chosen],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, chosen), Zone::Hand);
}

#[test]
fn civic_wayfinder_search_may_be_declined() {
    let mut e = lk::game(SEED, &[], &[], &[civic_wayfinder()], &[]);
    let lib_before = library_size(&e, lk::P0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, civic_wayfinder());

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(hand_size(&e, lk::P0), 0);
    assert_eq!(library_size(&e, lk::P0), lib_before);
}

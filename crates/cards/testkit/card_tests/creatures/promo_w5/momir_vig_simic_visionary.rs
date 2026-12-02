//! `dis/momir_vig_simic_visionary.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::event::Cause;
use baylee_engine::zone::ZonePosition;

fn momir_vig_simic_visionary() -> CardIndex {
    card_index("6202d1cf-5359-4783-846d-7f35460e42b4")
}

/// Casting a blue creature reveals the top card and draws it only if it's a creature;
/// casting a green creature searches a creature card to the top of your library.
#[test]
fn momir_vig_tutors_on_green_creature_and_reveals_creature_to_hand_on_blue() {
    let mut e = lk::game(
        SEED,
        &[momir_vig_simic_visionary()],
        &[],
        &[
            air_elemental(),
            plains(),
            grizzly_bears(),
            index::PRODIGAL_SORCERER,
            index::PRODIGAL_SORCERER,
        ],
        &[],
    );
    let air_el = in_hand(&e, lk::P0, air_elemental()).expect("Air Elemental in hand");
    let top_land = in_hand(&e, lk::P0, plains()).expect("Plains in hand");
    {
        let st = e.dev_state_mut(lk::P0).unwrap();
        st.move_object(
            air_el,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
        st.move_object(
            top_land,
            ZoneLocation::Library(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    }
    e.refresh_offer();

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 5),
            (ManaColor::Blue, 2),
            (ManaColor::Green, 2),
        ],
    );

    // Blue creature with Plains on top: Plains is not a creature, stays on top.
    let hand_before = hand_size(&e, lk::P0);
    lk::cast_at(&mut e, lk::P0, index::PRODIGAL_SORCERER, &[], &[]);
    assert_eq!(hand_size(&e, lk::P0), hand_before - 1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P0)).last(),
        Some(&top_land)
    );

    // Green creature: search for Air Elemental and put it on top of library.
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![air_el],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P0)).last(),
        Some(&air_el)
    );

    // Second blue creature: reveals Air Elemental on top and puts it into hand.
    lk::cast_at(&mut e, lk::P0, index::PRODIGAL_SORCERER, &[], &[]);
    assert!(in_hand(&e, lk::P0, air_elemental()).is_some());
}

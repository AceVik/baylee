//! `crates/cards/sets/2004/src/chk/iname_death_aspect.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn iname_death_aspect() -> CardIndex {
    card_index("46c7f465-304c-4c4b-a1f6-9707706dbf94")
}

/// Iname, Death Aspect ({4}{B}{B} 4/4 Legendary Spirit):
/// "When Iname enters, you may search your library for any number of Spirit
/// cards, put them into your graveyard, then shuffle."
#[test]
fn iname_death_aspect_tutors_any_number_of_spirits_into_graveyard() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            iname_death_aspect(),
            index::LANTERN_KAMI,
            index::HEARTH_KAMI,
            index::GRIZZLY_BEARS,
        ],
        &[],
    );
    let spirit_a = in_hand(&e, lk::P0, index::LANTERN_KAMI).unwrap();
    let spirit_b = in_hand(&e, lk::P0, index::HEARTH_KAMI).unwrap();
    let bears = in_hand(&e, lk::P0, index::GRIZZLY_BEARS).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [spirit_a, spirit_b, bears] {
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
    let lib_before = library_size(&e, lk::P0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, iname_death_aspect());

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(min, 0, "may choose any number including zero");
    assert_eq!(max, 2, "two Spirit cards in library");
    assert_eq!(options.len(), 2, "non-Spirit cards excluded");
    assert!(options.contains(&spirit_a) && options.contains(&spirit_b));
    assert!(!options.contains(&bears));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![spirit_a, spirit_b],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, spirit_a), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, spirit_b), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bears), Zone::Library);
    assert_eq!(library_size(&e, lk::P0), lib_before - 2);
}

#[test]
fn iname_death_aspect_etb_search_may_be_declined() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            iname_death_aspect(),
            index::LANTERN_KAMI,
            index::HEARTH_KAMI,
        ],
        &[],
    );
    let spirit_a = in_hand(&e, lk::P0, index::LANTERN_KAMI).unwrap();
    let spirit_b = in_hand(&e, lk::P0, index::HEARTH_KAMI).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        for card in [spirit_a, spirit_b] {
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
    let lib_before = library_size(&e, lk::P0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, iname_death_aspect());

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        0
    );
    assert_eq!(library_size(&e, lk::P0), lib_before);
}

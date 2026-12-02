//! `crates/cards/sets/2000/src/nem/divining_witch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn divining_witch() -> CardIndex {
    card_index("ebd77c52-97ea-421f-99eb-c6e2263cdecf")
}

/// Divining Witch ({1}{B} 1/1 Human Spellshaper):
/// "{1}{B}, {T}, Discard a card: Choose a card name. Exile the top six cards
/// of your library, then reveal cards from the top of your library until you
/// reveal a card with the chosen name. Put that card into your hand and exile
/// all other cards revealed this way."
#[test]
fn divining_witch_exiles_top_six_then_reveals_until_named_card() {
    let mut e = lk::game(
        SEED,
        &[divining_witch()],
        &[],
        &[
            island(),
            index::LIGHTNING_BOLT,
            swamp(),
            swamp(),
            swamp(),
            swamp(),
            swamp(),
            swamp(),
            mountain(),
        ],
        &[],
    );
    let witch = lk::obj(&e, lk::P0, divining_witch());
    let bolt = in_hand(&e, lk::P0, index::LIGHTNING_BOLT).unwrap();
    let mtn = in_hand(&e, lk::P0, mountain()).unwrap();
    let swamps = mine(&e, lk::P0, swamp(), Zone::Hand);
    assert_eq!(swamps.len(), 6);

    // Stack library top-down: mountain, swamp x6, lightning_bolt, forest x60.
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        state
            .move_object(
                bolt,
                ZoneLocation::Library(lk::P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        for s in swamps {
            state
                .move_object(
                    s,
                    ZoneLocation::Library(lk::P0),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .unwrap();
        }
        state
            .move_object(
                mtn,
                ZoneLocation::Library(lk::P0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    e.refresh_offer();

    let discard_card = in_hand(&e, lk::P0, island()).expect("only Island remains in hand");
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, divining_witch(), 0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![discard_card],
        },
    )
    .unwrap();
    assert!(lk::tapped(&e, witch));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseCardName {
            card: index::LIGHTNING_BOLT,
            face: 0,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    // Top 6 (mountain + 5 swamps) exiled, then 6th swamp revealed and exiled,
    // then Lightning Bolt revealed and put into hand.
    assert!(in_hand(&e, lk::P0, index::LIGHTNING_BOLT).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P0)).len(), 7);
    assert!(in_graveyard(&e, lk::P0, island()).is_some());
    assert_eq!(library_size(&e, lk::P0), 60);
}

/// Naming a card absent from the library exiles the top six plus every
/// remaining card revealed from the library.
#[test]
fn divining_witch_exiles_whole_library_when_named_card_is_absent() {
    let mut e = lk::game(SEED, &[divining_witch()], &[], &[island()], &[]);
    let discard_card = in_hand(&e, lk::P0, island()).unwrap();
    let lib_before = library_size(&e, lk::P0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, divining_witch(), 0);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![discard_card],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseCardName {
            card: sol_ring(),
            face: 0,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(library_size(&e, lk::P0), 0);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Exile(lk::P0)).len(),
        lib_before
    );
    assert_eq!(hand_size(&e, lk::P0), 0);
}

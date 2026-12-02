//! `cards/creatures/promo_w3/root_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn root_elemental() -> CardIndex {
    card_index("182d38b4-48bb-4050-a19a-c0a6bb241bbd")
}

/// Root Elemental ({4}{G}{G} 6/5 Elemental):
/// "Morph {5}{G}{G}"
/// "When this creature is turned face up, you may put a creature card from your
/// hand onto the battlefield."
#[test]
fn root_elemental_morph_puts_creature_from_hand_onto_battlefield_or_declines() {
    // Accept: put Craw Wurm from hand onto the battlefield untapped.
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[root_elemental(), craw_wurm(), lightning_bolt()],
        &[],
    );
    let wurm = in_hand(&e, lk::P0, craw_wurm()).unwrap();
    let bolt = in_hand(&e, lk::P0, lightning_bolt()).unwrap();

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, root_elemental());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let root = lk::obj(&e, lk::P0, root_elemental());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 5), (ManaColor::Green, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: root,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {5}{G}{G}");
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
        unreachable!();
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&wurm));
    assert!(
        !options.contains(&bolt),
        "only creature cards may be put onto the battlefield"
    );
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![wurm],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, root), (6, 5));
    assert_eq!(lk::zone_of(&e, wurm), Zone::Battlefield);
    assert!(!lk::tapped(&e, wurm));

    // Decline: choose 0 cards, Craw Wurm stays in hand.
    let mut e_decline = lk::game(SEED, &[], &[], &[root_elemental(), craw_wurm()], &[]);
    let wurm2 = in_hand(&e_decline, lk::P0, craw_wurm()).unwrap();
    lk::float(&mut e_decline, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e_decline, lk::P0, root_elemental());
    if matches!(e_decline.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e_decline, CastModeKind::Disguise);
        e_decline
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::settle(&mut e_decline);

    let root2 = lk::obj(&e_decline, lk::P0, root_elemental());
    lk::float(
        &mut e_decline,
        lk::P0,
        &[(ManaColor::Colorless, 5), (ManaColor::Green, 2)],
    );
    e_decline
        .apply(
            lk::P0,
            PlayerAction::ActivateAbility {
                source: root2,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .unwrap();
    pass_until(&mut e_decline, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e_decline
        .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e_decline);
    assert_eq!(lk::zone_of(&e_decline, wurm2), Zone::Hand);
}

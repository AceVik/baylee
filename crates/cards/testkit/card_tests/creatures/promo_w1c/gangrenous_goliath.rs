//! `cards/creatures/ons/gangrenous_goliath.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gangrenous_goliath() -> CardIndex {
    card_index("103c6037-18ff-44d8-84a1-fd6bdb3040c5")
}

/// Gangrenous Goliath ({3}{B}{B} 4/4 Zombie Giant):
/// "Tap three untapped Clerics you control: Return this card from your
/// graveyard to your hand."
#[test]
fn gangrenous_goliath_taps_three_controlled_clerics_to_return_from_graveyard() {
    let mut e = lk::game(
        SEED,
        &[samite_healer(), samite_healer()],
        &[samite_healer()],
        &[gangrenous_goliath(), samite_healer()],
        &[],
    );
    let p1_healer = lk::obj(&e, lk::P1, samite_healer());
    let goliath_gy = hand_to_graveyard(&mut e, lk::P0, gangrenous_goliath());

    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("expected priority");
    };
    assert!(
        !legal.abilities.iter().any(|(id, _)| *id == goliath_gy),
        "two controlled Clerics are not enough even with an opponent's Cleric"
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, samite_healer());
    lk::settle(&mut e);

    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("expected priority");
    };
    assert!(
        legal
            .abilities
            .iter()
            .any(|(id, idx)| *id == goliath_gy && *idx == 0),
        "three controlled Clerics (including summoning-sick) unlock graveyard activation"
    );

    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: goliath_gy,
            ability_index: 0,
        },
    )
    .unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected Cleric tap cost prompt, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (3, 3));
    assert_eq!(options.len(), 3);
    assert!(!options.contains(&p1_healer));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: options.clone(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    for cleric in options {
        assert!(lk::tapped(&e, cleric));
    }
    let returned = in_hand(&e, lk::P0, gangrenous_goliath()).expect("Goliath returned to hand");
    assert!(in_graveyard(&e, lk::P0, gangrenous_goliath()).is_none());

    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("expected priority");
    };
    assert!(
        !legal.abilities.iter().any(|(id, _)| *id == returned),
        "cannot activate return ability outside graveyard"
    );
}

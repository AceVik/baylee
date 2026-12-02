//! `cards/creatures/ons/ancestor_s_prophet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ancestor_s_prophet() -> CardIndex {
    card_index("274ce6b0-af29-4afc-873b-b4126a67bd81")
}

/// Ancestor's Prophet ({4}{W} 1/5 Human Cleric):
/// "Tap five untapped Clerics you control: You gain 10 life."
#[test]
fn ancestor_s_prophet_taps_five_controlled_clerics_including_sick_ones_to_gain_ten_life() {
    let mut e = lk::game(
        SEED,
        &[
            ancestor_s_prophet(),
            samite_healer(),
            samite_healer(),
            samite_healer(),
        ],
        &[samite_healer()],
        &[samite_healer()],
        &[],
    );
    let p1_healer = lk::obj(&e, lk::P1, samite_healer());
    assert!(
        !lk::offered(&e, ancestor_s_prophet(), lk::P0, 0),
        "four controlled Clerics are not enough even with an opponent's Cleric"
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, samite_healer());
    lk::settle(&mut e);

    assert!(lk::offered(&e, ancestor_s_prophet(), lk::P0, 0));
    activate(&mut e, lk::P0, ancestor_s_prophet(), 0);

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
    assert_eq!((min, max), (5, 5));
    assert_eq!(options.len(), 5);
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
    assert_eq!(lk::life(&e, lk::P0), 30);
}

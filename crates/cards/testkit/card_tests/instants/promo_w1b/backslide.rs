//! `cards/instants/promo_w1b/backslide.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn backslide() -> CardIndex {
    card_index("6d9746bc-0b72-4ac4-b48a-742b63b1c41b")
}

#[test]
fn backslide_targets_only_face_up_morph_creature_turns_it_face_down_and_allows_unmorphing() {
    let mut engine = lk::game(
        SEED,
        &[index::EXALTED_ANGEL, grizzly_bears()],
        &[],
        &[index::WHIPCORDER, backslide()],
        &[],
    );
    let angel = lk::obj(&engine, lk::P0, index::EXALTED_ANGEL);
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut engine, lk::P0, index::WHIPCORDER);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Disguise);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::settle(&mut engine);
    let whipcorder = lk::obj(&engine, lk::P0, index::WHIPCORDER);
    assert!(
        engine
            .state()
            .object(whipcorder)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, backslide());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected Backslide target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&angel));
    assert!(!options.contains(&bears), "creature without morph excluded");
    assert!(
        !options.contains(&whipcorder),
        "already face-down creature lacks morph ability"
    );

    lk::aim(&mut engine, &[angel], &[]);
    lk::settle(&mut engine);
    assert!(
        engine
            .state()
            .object(angel)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&engine, angel), (2, 2));

    // Turned face down by Backslide, Exalted Angel can still turn face up via Morph {2}{W}{W}.
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 4)]);
    engine
        .apply(
            lk::P0,
            PlayerAction::ActivateAbility {
                source: angel,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .unwrap();
    assert!(
        !engine
            .state()
            .object(angel)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&engine, angel), (4, 5));
}

#[test]
fn backslide_cycling_discards_for_blue_and_draws_one() {
    let mut engine = lk::game(SEED, &[], &[], &[backslide()], &[]);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 1)]);
    let before = engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len();
    let card_obj = in_hand(&engine, lk::P0, backslide()).unwrap();
    let cycle_idx = kit::offered(&engine, card_obj)[0];
    kit::activate_object(&mut engine, lk::P0, card_obj, cycle_idx);
    assert!(in_graveyard(&engine, lk::P0, backslide()).is_some());
    assert_eq!(lk::pool_total(&engine, lk::P0), 0);
    lk::settle(&mut engine);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        before
    );
}

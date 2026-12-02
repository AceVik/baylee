//! `cards/instants/promo_w1b/dominaria_s_judgment.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn dominaria_s_judgment() -> CardIndex {
    card_index("41998d4d-ca01-4a9c-8bd6-399e4c3e25b1")
}

#[test]
fn dominaria_s_judgment_checks_controlled_basic_land_types_at_resolution() {
    let mut engine = lk::game(
        SEED,
        &[plains(), grizzly_bears()],
        &[white_knight(), gray_ogre()],
        &[dominaria_s_judgment(), mountain()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let knight = lk::obj(&engine, lk::P1, white_knight());
    let ogre = lk::obj(&engine, lk::P1, gray_ogre());

    // Only a Plains is controlled on resolution -> protection from white, not red.
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, lk::P0, dominaria_s_judgment());
    lk::settle(&mut engine);

    // Playing a Mountain afterwards does not retroactively add protection from red.
    let mtn = in_hand(&engine, lk::P0, mountain()).unwrap();
    engine
        .apply(lk::P0, PlayerAction::PlayLand { card: mtn })
        .unwrap();

    let offer = lk::attack(&mut engine, &[bears]);
    assert!(
        !lk::may_block(&offer, knight, bears),
        "Plains gave protection from white"
    );
    assert!(
        lk::may_block(&offer, ogre, bears),
        "Mountain played after resolution did not grant protection from red"
    );
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
}

#[test]
fn dominaria_s_judgment_grants_all_five_protections_with_dual_lands_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[
            plains(),
            index::TROPICAL_ISLAND,
            badlands(),
            grizzly_bears(),
        ],
        &[
            white_knight(),
            index::HORNED_TURTLE,
            scathe_zombies(),
            gray_ogre(),
            grizzly_bears(),
        ],
        &[dominaria_s_judgment(), shock()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let p1_w = lk::obj(&engine, lk::P1, white_knight());
    let p1_u = lk::obj(&engine, lk::P1, index::HORNED_TURTLE);
    let p1_b = lk::obj(&engine, lk::P1, scathe_zombies());
    let p1_r = lk::obj(&engine, lk::P1, gray_ogre());
    let p1_g = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, lk::P0, dominaria_s_judgment());
    lk::settle(&mut engine);

    let offer = lk::attack(&mut engine, &[my_bears]);
    for blocker in [p1_w, p1_u, p1_b, p1_r, p1_g] {
        assert!(!lk::may_block(&offer, blocker, my_bears));
    }
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);

    // Protection wears off at cleanup.
    kit::walk_to_next_own_main(&mut engine, lk::P0);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, lk::P0, shock(), &[my_bears], &[]);
    assert!(on_battlefield(&engine, lk::P0, grizzly_bears()).is_none());
}

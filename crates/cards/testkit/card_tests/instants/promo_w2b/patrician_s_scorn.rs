//! `cards/instants/promo_w2b/patrician_s_scorn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn patrician_s_scorn() -> CardIndex {
    card_index("0dc9acfb-3f8b-4a34-b44c-5cc62689904b")
}

#[test]
fn patrician_s_scorn_free_after_another_white_spell_and_destroys_all_enchantments() {
    let mut engine = lk::game(
        SEED,
        &[index::GLORIOUS_ANTHEM],
        &[index::CRUSADE],
        &[patrician_s_scorn(), white_knight()],
        &[],
    );
    let scorn = in_hand(&engine, lk::P0, patrician_s_scorn()).unwrap();

    // Without floating mana or a prior white spell, Patrician's Scorn is not castable.
    assert!(!lk::castable(&engine, lk::P0, scorn));

    // Cast White Knight (a white spell) -> now Patrician's Scorn is castable for {0}.
    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, lk::P0, white_knight());
    lk::settle(&mut engine);
    assert_eq!(lk::pool_total(&engine, lk::P0), 0);

    assert!(lk::castable(&engine, lk::P0, scorn));
    cast_with_floating(&mut engine, lk::P0, patrician_s_scorn());
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alt = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine.apply(lk::P0, PlayerAction::ChooseMode(alt)).unwrap();
    }
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P0, index::GLORIOUS_ANTHEM).is_some());
    assert!(in_graveyard(&engine, lk::P1, index::CRUSADE).is_some());
}

//! `cards/2005/src/bok/torrent_of_stone.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "bc6ee33a-4245-4edb-a6b3-0bdcc2883fbc"
fn torrent_of_stone() -> CardIndex {
    card_index("bc6ee33a-4245-4edb-a6b3-0bdcc2883fbc")
}

/// Torrent of Stone ({3}{R}): deals 4 damage to target creature (not players).
#[test]
fn torrent_of_stone_deals_4_damage_to_target_creature() {
    let mut engine = lk::game(SEED, &[], &[index::SERRA_ANGEL], &[torrent_of_stone()], &[]);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut engine, P0, torrent_of_stone());
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected creature target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&angel));
    assert!(
        player_options.is_empty(),
        "targets creatures only, not players"
    );
    lk::aim(&mut engine, &[angel], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, angel), Zone::Graveyard);
}

/// Splice onto Arcane—Sacrifice two Mountains: splices onto Ethereal Haze by
/// sacrificing two Mountains (excluding non-Mountains), deals 4 damage to
/// target creature, and keeps Torrent of Stone in hand.
#[test]
fn torrent_of_stone_splices_by_sacrificing_two_mountains() {
    let mut engine = lk::game(
        SEED,
        &[index::MOUNTAIN, index::MOUNTAIN, index::FOREST],
        &[index::SERRA_ANGEL],
        &[torrent_of_stone(), index::ETHEREAL_HAZE],
        &[],
    );
    let mountains = all_on_battlefield(&engine, P0, index::MOUNTAIN);
    assert_eq!(mountains.len(), 2);
    let forest_id = lk::obj(&engine, P0, index::FOREST);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let torrent = in_hand(&engine, P0, torrent_of_stone()).expect("Torrent in hand");

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    splice_onto_arcane(&mut engine, P0, index::ETHEREAL_HAZE, torrent);
    lk::aim(&mut engine, &[angel], &[]);

    // Two sequential Mountain sacrifices (Forest must never be offered).
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected first Mountain sacrifice, got {:?}",
            engine.pending()
        );
    };
    assert!(
        !options.contains(&forest_id),
        "only Mountains can pay splice cost"
    );
    assert_eq!(options.len(), 2);
    choose_objects(&mut engine, &[mountains[0]]);

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected second Mountain sacrifice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![mountains[1]]);
    choose_objects(&mut engine, &[mountains[1]]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, mountains[0]), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, mountains[1]), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, forest_id), Zone::Battlefield);
    assert_eq!(lk::zone_of(&engine, angel), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, torrent), Zone::Hand);
}

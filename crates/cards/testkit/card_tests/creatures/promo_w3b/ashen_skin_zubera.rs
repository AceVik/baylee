//! `crates/cards/sets/2004/src/chk/ashen_skin_zubera.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

/// Ashen-Skin Zubera ({1}{B} 1/2 Zubera Spirit):
/// "When this creature dies, target opponent discards a card for each Zubera
/// that died this turn."
#[test]
fn ashen_skin_zubera_forces_target_opponent_to_discard_per_dead_zubera() {
    let mut e = lk::game(
        SEED,
        &[ashen_skin_zubera(), index::DRIPPING_TONGUE_ZUBERA],
        &[],
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[plains(), island(), swamp()],
    );
    let ashen = lk::obj(&e, lk::P0, ashen_skin_zubera());
    let green_z = lk::obj(&e, lk::P0, index::DRIPPING_TONGUE_ZUBERA);

    // Kill Dripping-Tongue Zubera first, then kill Ashen-Skin Zubera -> 2 Zuberas died this turn.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[green_z], &[]);

    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[ashen], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player_options, vec![lk::P1], "must target an opponent");
    lk::aim(&mut e, &[], &[lk::P1]);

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
    assert_eq!(player, lk::P1);
    // equalize asks for the cards to KEEP: 3 in hand - 2 discarded = keep 1.
    assert_eq!(
        (min, max),
        (1, 1),
        "3 cards in hand - 2 Zuberas died -> keep 1, discard 2"
    );
    let keep: Vec<ObjectId> = options.into_iter().take(1).collect();
    e.apply(lk::P1, PlayerAction::ChooseObjects { objects: keep })
        .unwrap();
    lk::settle(&mut e);

    assert_eq!(hand_size(&e, lk::P1), 1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        2
    );
}

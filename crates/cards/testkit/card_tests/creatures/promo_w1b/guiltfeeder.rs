//! `crates/cards/sets/2002/src/jud/guiltfeeder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn guiltfeeder() -> CardIndex {
    card_index("0285bd20-f49e-48f7-8c8c-960f9fbe4d34")
}

/// Guiltfeeder ({3}{B}{B} 0/4 Horror, Fear):
/// Fear restricts blocking to artifact and/or black creatures; when attacking
/// and unblocked, defending player loses 1 life for each card in their
/// graveyard (and 0 if blocked).
#[test]
fn guiltfeeder_has_fear_and_drains_defending_player_by_graveyard_size_only_when_unblocked() {
    let mut e = lk::game(
        SEED,
        &[guiltfeeder()],
        &[index::GRIZZLY_BEARS, index::MEMNITE, index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    seed_graveyard(&mut e, lk::P0, 2);
    seed_graveyard(&mut e, lk::P1, 5);
    let feeder = lk::obj(&e, lk::P0, guiltfeeder());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let memnite = lk::obj(&e, lk::P1, index::MEMNITE);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);
    assert!(keywords(&e, feeder).contains(KeywordSet::FEAR));

    let offer = lk::attack(&mut e, &[feeder]);
    assert!(
        !lk::may_block(&offer, bears, feeder),
        "Fear prevents non-artifact, non-black Grizzly Bears from blocking"
    );
    assert!(
        lk::may_block(&offer, memnite, feeder),
        "Fear allows artifact creature Memnite to block"
    );
    assert!(
        lk::may_block(&offer, zombies, feeder),
        "Fear allows black creature Scathe Zombies to block"
    );

    // Unblocked: defending player loses 1 life per card in their own graveyard (5).
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P1),
        15,
        "defending player lost 5 life for their 5 graveyard cards (ignoring P0's 2)"
    );

    // Blocked: trigger does not fire and defending player loses no life.
    let mut e_blk = lk::game(
        SEED,
        &[guiltfeeder()],
        &[index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    seed_graveyard(&mut e_blk, lk::P1, 5);
    let feeder_b = lk::obj(&e_blk, lk::P0, guiltfeeder());
    let zombies_b = lk::obj(&e_blk, lk::P1, index::SCATHE_ZOMBIES);

    let _ = lk::attack(&mut e_blk, &[feeder_b]);
    lk::block(&mut e_blk, &[(zombies_b, feeder_b)]);
    lk::through_combat(&mut e_blk);
    assert_eq!(
        lk::life(&e_blk, lk::P1),
        20,
        "blocked Guiltfeeder does not trigger"
    );
}

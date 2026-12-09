//! `sets/2013/src/dgm/renounce_the_guilds.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn renounce_the_guilds() -> CardIndex {
    card_index("c854f9e8-6a1c-4515-9912-3847978bf5d5")
}

/// Renounce the Guilds (`c854f9e8-6a1c-4515-9912-3847978bf5d5`) — {1}{W} Instant:
/// "Each player sacrifices a multicolored permanent of their choice."
#[test]
fn renounce_the_guilds_forces_each_player_to_sacrifice_a_multicolored_permanent() {
    let mut e = lk::game(
        SEED,
        &[index::LOTLETH_TROLL, index::GRIZZLY_BEARS, index::SOL_RING],
        &[index::LOTLETH_TROLL, index::HILL_GIANT],
        &[renounce_the_guilds()],
        &[],
    );
    let p0_troll = lk::obj(&e, P0, index::LOTLETH_TROLL);
    let p0_bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let p0_ring = lk::obj(&e, P0, index::SOL_RING);
    let p1_troll = lk::obj(&e, P1, index::LOTLETH_TROLL);
    let p1_giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, renounce_the_guilds());
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    // APNAP: P0 chooses first among multicolored permanents only, then P1 chooses.
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected P0 sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!((player, options), (P0, vec![p0_troll]));
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![p0_troll],
        },
    )
    .unwrap();

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected P1 sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!((player, options), (P1, vec![p1_troll]));
    e.apply(
        P1,
        PlayerAction::ChooseObjects {
            objects: vec![p1_troll],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, p0_troll), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, p1_troll), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, p0_bears),
        Zone::Battlefield,
        "monocolored spared"
    );
    assert_eq!(
        lk::zone_of(&e, p0_ring),
        Zone::Battlefield,
        "colorless spared"
    );
    assert_eq!(
        lk::zone_of(&e, p1_giant),
        Zone::Battlefield,
        "monocolored spared"
    );
}

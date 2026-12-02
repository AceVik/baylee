//! `crates/cards/sets/2006/src/gpt/scorched_rusalka.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn scorched_rusalka() -> CardIndex {
    card_index("dd05fd8e-f25e-4b9e-b162-afea1b248282")
}

/// Scorched Rusalka ({R} 1/1 Spirit):
/// "{R}, Sacrifice a creature: This creature deals 1 damage to target player
/// or planeswalker."
#[test]
fn scorched_rusalka_sacrifices_creature_to_ping_player_or_planeswalker() {
    let mut e = lk::game(
        SEED,
        &[scorched_rusalka(), index::LANTERN_KAMI],
        &[index::GRIZZLY_BEARS, index::OKO_THIEF_OF_CROWNS],
        &[],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, index::LANTERN_KAMI);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let oko = lk::obj(&e, lk::P1, index::OKO_THIEF_OF_CROWNS);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, lk::P0, scorched_rusalka(), 0);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert!(options.contains(&oko));
    assert!(!options.contains(&bears), "creatures are not legal targets");
    assert!(player_options.contains(&lk::P1));
    lk::aim(&mut e, &[], &[lk::P1]);

    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&kami));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![kami],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 19);
}

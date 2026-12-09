//! `sets/2013/src/gtc/devour_flesh.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn devour_flesh() -> CardIndex {
    card_index("6c40f825-836e-4b76-8e43-267b4abf013b")
}

/// Devour Flesh (`6c40f825-836e-4b76-8e43-267b4abf013b`) — {1}{B} Instant:
/// "Target player sacrifices a creature of their choice, then gains life equal to that
/// creature's toughness."
#[test]
fn devour_flesh_sacrifices_chosen_creature_and_gains_its_toughness() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::WALL_OF_STONE, index::GRIZZLY_BEARS],
        &[devour_flesh()],
        &[],
    );
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);

    lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    lk::announce(&mut e, P0, devour_flesh(), 0, 0, &[], &[P1]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, P1);
    assert!(options.contains(&wall) && options.contains(&bears));
    e.apply(
        P1,
        PlayerAction::ChooseObjects {
            objects: vec![wall],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, wall), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(
        lk::life(&e, P1),
        28,
        "gained 8 life equal to Wall of Stone's toughness"
    );
}

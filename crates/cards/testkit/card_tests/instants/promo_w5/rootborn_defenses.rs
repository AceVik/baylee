//! `sets/2012/src/rtr/rootborn_defenses.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn rootborn_defenses() -> CardIndex {
    card_index("04046ae4-5c51-434b-930c-f3b1d348bf4b")
}

/// Rootborn Defenses (`04046ae4-5c51-434b-930c-f3b1d348bf4b`) — {2}{W} Instant:
/// "Populate. Creatures you control gain indestructible until end of turn."
#[test]
fn rootborn_defenses_populates_and_saves_all_your_creatures_from_wrath() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[
            index::RAISE_THE_ALARM,
            rootborn_defenses(),
            index::WRATH_OF_GOD,
        ],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);

    lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, rootborn_defenses());
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected populate choice, got {:?}", e.pending());
    };
    assert_eq!((player, options.len()), (P0, 2));
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    // Wrath of God destroys opponent's Giant while Bears and all 3 Soldier tokens survive.
    lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
    lk::cast_at(&mut e, P0, index::WRATH_OF_GOD, &[], &[]);

    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    let tokens = e
        .state()
        .battlefield_seen()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == P0 && o.token.is_some())
        })
        .count();
    assert_eq!(
        tokens, 3,
        "all three Soldier tokens including populated copy survived"
    );
}

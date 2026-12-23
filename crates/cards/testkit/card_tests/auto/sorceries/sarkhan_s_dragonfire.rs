//! `cards/2018/src/m19/sarkhan_s_dragonfire.rs`, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use lk::{P0, P1};

fn sarkhan_s_dragonfire() -> CardIndex {
    card_index("2a08d878-7816-4d0a-9532-4f2d3c8eee90")
}

/// Casts it at `target`, a red card on top of the library with a green one
/// below, and stops at the question which card goes to hand. Answers the five
/// cards on top as the spell found them, top card last.
#[track_caller]
fn dragonfire_at(
    objects: &[ObjectId],
    players: &[PlayerId],
    e: &mut Engine<RegistryLookup>,
) -> Vec<ObjectId> {
    lk::put_on_top(e, P0, index::GRIZZLY_BEARS);
    lk::put_on_top(e, P0, index::SHOCK);
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    let looked_at = library[library.len() - 5..].to_vec();
    lk::float(e, P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(e, P0, sarkhan_s_dragonfire());
    lk::aim(e, objects, players);
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    looked_at
}

fn game() -> Engine<RegistryLookup> {
    lk::game_at(
        RULES_REVISION,
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[sarkhan_s_dragonfire(), index::GRIZZLY_BEARS, index::SHOCK],
        &[],
    )
}

/// "Sarkhan's Dragonfire deals 3 damage to any target. Look at the top five
/// cards of your library. You may reveal a red card from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn it_burns_and_takes_a_red_card_and_the_rest_goes_down_at_random() {
    let mut e = game();
    let looked_at = dragonfire_at(&[], &[P1], &mut e);
    assert_eq!(lk::life(&e, P1), 17);
    let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
        unreachable!()
    };
    let shock = looked_at[4];
    assert_eq!(options, [shock], "the only red card of the five");
    assert_eq!(min, 0, "\"you may reveal\"");
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![shock],
        },
    )
    .unwrap();
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "nobody is asked for an order: {:?}",
        e.pending()
    );
    assert_eq!(lk::zone_of(&e, shock), Zone::Hand);
    let bottom = e.state().zones.list(ZoneLocation::Library(P0))[..4].to_vec();
    for card in &looked_at[..4] {
        assert!(bottom.contains(card), "{card:?} is on the bottom");
    }
}

/// "Any target" is a creature too, and the red card may stay.
#[test]
fn it_kills_a_creature_and_the_red_card_may_be_left() {
    let mut e = game();
    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    let looked_at = dragonfire_at(&[giant], &[], &mut e);
    e.apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    let bottom = e.state().zones.list(ZoneLocation::Library(P0))[..5].to_vec();
    for card in &looked_at {
        assert!(bottom.contains(card), "{card:?} is on the bottom");
    }
}

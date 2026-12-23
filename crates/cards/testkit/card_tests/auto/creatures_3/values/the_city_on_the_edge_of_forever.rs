//! The City on the Edge of Forever (TRK), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "I — All artifacts and creatures phase out. Create a 0/1 white Human
/// creature token with 'Permanents can't phase in.' II — You draw two cards and
/// each player loses 2 life. III — Sacrifice a creature token. If you do, you
/// gain 5 life."
#[test]
fn the_city_keeps_everything_out_until_its_human_is_gone() {
    let (thopter, bears) = (index::ORNITHOPTER, index::GRIZZLY_BEARS);
    let mut e = lk::game_now(
        SEED,
        &[thopter, index::GLORIOUS_ANTHEM],
        &[bears],
        &[index::THE_CITY_ON_THE_EDGE_OF_FOREVER],
        &[],
    );
    let seen = |e: &Engine<RegistryLookup>, seat, card| {
        on_battlefield(e, seat, card).is_some_and(|id| {
            !e.state()
                .object(id)
                .expect("on the battlefield")
                .status
                .contains(Status::PHASED_OUT)
        })
    };
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 4), (ManaColor::Black, 1)],
    );
    lk::cast_at(
        &mut e,
        lk::P0,
        index::THE_CITY_ON_THE_EDGE_OF_FOREVER,
        &[],
        &[],
    );
    assert!(!seen(&e, lk::P0, thopter) && !seen(&e, lk::P1, bears));
    assert!(seen(&e, lk::P0, index::GLORIOUS_ANTHEM), "an enchantment");
    let human = tokens_of(&e, lk::P0);
    assert_eq!(human.len(), 1);
    assert_eq!(pt(&e, human[0]), (1, 2), "0/1 under the Anthem");

    let held = lk::cards_in_hand(&e, lk::P0);
    lk::next_main(&mut e, lk::P0);
    assert!(
        !seen(&e, lk::P0, thopter) && !seen(&e, lk::P1, bears),
        "both untap steps have passed"
    );
    assert_eq!(lk::cards_in_hand(&e, lk::P0), held + 1 + 2);
    assert_eq!([lk::life(&e, lk::P0), lk::life(&e, lk::P1)], [18, 18]);

    let (player, offered) = lk::card_choice(&mut e);
    assert_eq!((player, offered), (lk::P0, human), "the one creature token");
    let tokens = tokens_of(&e, lk::P0);
    lk::choose(&mut e, &tokens);
    lk::settle(&mut e);
    assert!(tokens_of(&e, lk::P0).is_empty());
    assert_eq!(lk::life(&e, lk::P0), 18 + 5);
    assert!(on_battlefield(&e, lk::P0, index::THE_CITY_ON_THE_EDGE_OF_FOREVER).is_none());
    assert!(
        !seen(&e, lk::P0, thopter),
        "it was still there as they untapped"
    );
    lk::next_main(&mut e, lk::P1);
    assert!(seen(&e, lk::P1, bears) && !seen(&e, lk::P0, thopter));
    lk::next_main(&mut e, lk::P0);
    assert!(seen(&e, lk::P0, thopter));
}

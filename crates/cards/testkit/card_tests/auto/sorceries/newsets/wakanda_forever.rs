//! Wakanda Forever! (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn wakanda_forever() -> CardIndex {
    card_index("b8add484-8ed1-4a1c-aff9-dec65d60e4b1")
}

/// The top six, top first: Bears, Bolt, Bonesplitter, Giant and two Forests;
/// the seventh card is one more creature.
fn cast_it() -> (Engine<RegistryLookup>, Vec<ObjectId>, ObjectId) {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[
            wakanda_forever(),
            index::GRIZZLY_BEARS,
            index::LIGHTNING_BOLT,
            index::BONESPLITTER,
            index::HILL_GIANT,
            index::DAUTHI_SLAYER,
        ],
        &[],
    );
    let seventh = lk::put_on_top(&mut e, lk::P0, index::DAUTHI_SLAYER);
    let state = e.dev_state_mut(lk::P0).expect("the harness may set up");
    let library = state.zones.list(ZoneLocation::Library(lk::P0));
    let forests = [library[0], library[1]];
    for forest in forests {
        state
            .move_object(
                forest,
                ZoneLocation::Library(lk::P0),
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Setup,
            )
            .expect("a library card may be moved");
    }
    for card in [
        index::HILL_GIANT,
        index::BONESPLITTER,
        index::LIGHTNING_BOLT,
        index::GRIZZLY_BEARS,
    ] {
        lk::put_on_top(&mut e, lk::P0, card);
    }
    let six = lk::top_of(&e, lk::P0, 6);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 6)]);
    cast_with_floating(&mut e, lk::P0, wakanda_forever());
    (e, six, seventh)
}

/// "Put a permanent card from among them onto the battlefield with an
/// indestructible counter on it. You may put a permanent card from among them
/// into your hand. Put the rest into your graveyard."
#[test]
fn wakanda_forever_puts_one_in_play_one_in_hand_and_the_rest_in_the_graveyard() {
    let (mut e, six, seventh) = cast_it();
    let [bears, bolt, splitter, giant, forest_a, forest_b] = six[..] else {
        panic!("six cards")
    };
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 5, "an instant is no permanent card");
    assert!(!options.contains(&bolt) && options.contains(&forest_a));
    assert!(!options.contains(&seventh), "only six are revealed");
    lk::choose(&mut e, &[bears]);

    let (_, options) = lk::card_choice(&mut e);
    assert!(!options.contains(&bears) && !options.contains(&bolt));
    assert!(options.contains(&splitter) && options.contains(&giant));
    lk::choose(&mut e, &[splitter]);
    lk::settle(&mut e);

    assert_eq!(
        on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS),
        Some(bears)
    );
    assert_eq!(counters_on(&e, bears, CounterKind::Indestructible), 1);
    assert!(keywords(&e, bears).contains(KeywordSet::INDESTRUCTIBLE));
    assert_eq!(lk::zone_of(&e, splitter), Zone::Hand);
    for rest in [bolt, giant, forest_a, forest_b] {
        assert_eq!(lk::zone_of(&e, rest), Zone::Graveyard);
    }
    assert_eq!(lk::zone_of(&e, seventh), Zone::Library);
}

/// Both sentences say "may": a player who takes neither puts all six into the
/// graveyard.
#[test]
fn wakanda_forever_may_take_neither_card() {
    let (mut e, six, seventh) = cast_it();
    for _ in 0..2 {
        lk::card_choice(&mut e);
        lk::choose(&mut e, &[]);
    }
    lk::settle(&mut e);
    for card in six {
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    }
    assert_eq!(lk::top_of(&e, lk::P0, 1), [seventh]);
}

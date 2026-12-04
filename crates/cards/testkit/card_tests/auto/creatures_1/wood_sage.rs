use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{FOREST, GRIZZLY_BEARS, HILL_GIANT, PLAINS};

fn activate_and_name_bears(engine: &mut Engine<RegistryLookup>, sage: CardIndex) {
    let seat = lk::P0;
    activate(engine, seat, sage, 0);
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    assert!(
        engine
            .apply(
                seat,
                PlayerAction::ChooseCardName {
                    card: FOREST,
                    face: 0
                }
            )
            .is_err()
    );
    engine
        .apply(
            seat,
            PlayerAction::ChooseCardName {
                card: GRIZZLY_BEARS,
                face: 0,
            },
        )
        .unwrap();
    lk::settle(engine);
}

#[test]
fn wood_sage_takes_all_named_creatures_from_only_the_top_four() {
    let sage = card_index("6fde7bb3-2539-411f-8733-36ce9595dfd5");
    let p0 = lk::P0;
    let mut engine = lk::game(
        SEED,
        &[sage],
        &[],
        &[
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            PLAINS,
            HILL_GIANT,
        ],
        &[],
    );
    let deeper_match = hand_to_library_top(&mut engine, p0, GRIZZLY_BEARS);
    let land = hand_to_library_top(&mut engine, p0, PLAINS);
    let second_match = hand_to_library_top(&mut engine, p0, GRIZZLY_BEARS);
    let wrong_creature = hand_to_library_top(&mut engine, p0, HILL_GIANT);
    let first_match = hand_to_library_top(&mut engine, p0, GRIZZLY_BEARS);

    activate_and_name_bears(&mut engine, sage);

    let hand = engine.state().zones.list(ZoneLocation::Hand(p0));
    assert!(hand.contains(&first_match) && hand.contains(&second_match));
    let graveyard = engine.state().zones.list(ZoneLocation::Graveyard(p0));
    assert!(graveyard.contains(&land) && graveyard.contains(&wrong_creature));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).last(),
        Some(&deeper_match)
    );
}

#[test]
fn wood_sage_mills_all_remaining_cards_when_a_short_library_contains_no_match() {
    let sage = card_index("6fde7bb3-2539-411f-8733-36ce9595dfd5");
    let p0 = lk::P0;
    let mut engine = lk::game(SEED, &[sage], &[], &[], &[]);
    let cards = library_size(&engine, p0);
    seed_graveyard(&mut engine, p0, cards - 2);
    let remaining = engine
        .state()
        .zones
        .list(ZoneLocation::Library(p0))
        .to_vec();
    let hand = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    activate_and_name_bears(&mut engine, sage);

    assert_eq!(library_size(&engine, p0), 0);
    assert!(remaining.iter().all(|card| {
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .contains(card)
    }));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand
    );
}

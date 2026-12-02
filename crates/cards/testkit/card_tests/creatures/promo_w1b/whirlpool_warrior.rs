//! `crates/cards/sets/2001/src/apc/whirlpool_warrior.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn whirlpool_warrior() -> CardIndex {
    card_index("b7a1c54b-bb2f-4423-865a-ad114cd18c76")
}

fn hand_to_library_moves(e: &Engine<RegistryLookup>, owner: PlayerId) -> usize {
    e.state()
        .journal
        .entries()
        .iter()
        .filter(|entry| {
            matches!(
                entry.event,
                GameEvent::ZoneChanged {
                    object,
                    from: Zone::Hand,
                    to: Zone::Library,
                    ..
                } if e.state().object(object).is_some_and(|o| o.owner == owner)
            )
        })
        .count()
}

/// Whirlpool Warrior ({2}{U} 2/2 Merfolk Warrior):
/// ETB shuffles your hand and redraws that many; "{R}, Sacrifice this creature"
/// makes each player shuffle their own hand and draw their own card count.
#[test]
fn whirlpool_warrior_wheels_self_on_etb_and_each_player_on_sacrifice() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[whirlpool_warrior(), swamp(), mountain()],
        &[plains(), plains(), plains()],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, whirlpool_warrior());
    lk::settle(&mut e);

    // ETB wheeled only P0 (2 cards); P1 (3 cards) was untouched.
    assert!(on_battlefield(&e, lk::P0, whirlpool_warrior()).is_some());
    assert_eq!(hand_to_library_moves(&e, lk::P0), 2);
    assert_eq!(hand_to_library_moves(&e, lk::P1), 0);
    assert_eq!(hand_size(&e, lk::P0), 2);
    assert_eq!(hand_size(&e, lk::P1), 3);

    // Activate "{R}, Sacrifice this creature": each player shuffles and redraws their own count.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::use_ability(&mut e, lk::P0, whirlpool_warrior(), 1, &[], &[]);

    assert!(on_battlefield(&e, lk::P0, whirlpool_warrior()).is_none());
    assert!(in_graveyard(&e, lk::P0, whirlpool_warrior()).is_some());
    assert_eq!(hand_to_library_moves(&e, lk::P0), 4, "P0 shuffled 2 again");
    assert_eq!(hand_to_library_moves(&e, lk::P1), 3, "P1 shuffled 3");
    assert_eq!(hand_size(&e, lk::P0), 2, "P0 drew back 2");
    assert_eq!(hand_size(&e, lk::P1), 3, "P1 drew back 3");
    assert_eq!(library_size(&e, lk::P0), 60);
    assert_eq!(library_size(&e, lk::P1), 60);
}

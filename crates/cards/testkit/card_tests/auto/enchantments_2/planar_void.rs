//! Planar Void, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn planar_void() -> CardIndex {
    card_index("994e27e1-0bff-47c9-a1e6-b9e3ae4ffb1e")
}

fn table(
    seed: u64,
    hand: &[CardIndex],
    mine: &[CardIndex],
    theirs: &[CardIndex],
) -> Engine<RegistryLookup> {
    let mut engine = Duel::new(seed, forest())
        .hand(0, hand)
        .battlefield(0, mine)
        .battlefield(1, theirs)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);
    for player in &mut engine.state.players {
        for color in ManaColor::ALL {
            player.mana_pool.add(color, 30);
        }
    }
    engine.refresh_offer();
    engine
}

#[test]
fn planar_void_exiles_cards_from_both_graveyards_after_they_arrive() {
    let mut engine = table(
        149,
        &[index::THOUGHT_SCOUR],
        &[planar_void(), index::REITO_LANTERN],
        &[],
    );
    cast_with_floating(&mut engine, P0, index::THOUGHT_SCOUR);
    engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    pass_until(&mut engine, |engine| {
        in_graveyard(engine, P0, index::THOUGHT_SCOUR).is_some()
    });

    let spell = in_graveyard(&engine, P0, index::THOUGHT_SCOUR).unwrap();
    let milled = engine.state().zones.list(ZoneLocation::Graveyard(P1));
    let &[saved, other] = milled.as_slice() else {
        panic!("both milled cards must reach the opponent's graveyard before exile");
    };
    assert_eq!(engine.state().zones.list(ZoneLocation::Stack).len(), 3);

    // Both graveyards can be used while the three triggered abilities wait.
    // The trigger for a milled card cannot act on it once it has moved again.
    activate(&mut engine, P0, index::REITO_LANTERN, 0);
    aim_at(&mut engine, P0, saved);
    pass_until(&mut engine, stack_is_empty);

    let zones = &engine.state().zones;
    assert!(zones.contains(spell, ZoneLocation::Exile(P0)));
    assert!(zones.contains(other, ZoneLocation::Exile(P1)));
    assert_eq!(zones.list(ZoneLocation::Library(P1)).first(), Some(&saved));
}

#[test]
fn planar_void_cannot_see_enchantments_destroyed_with_it() {
    let mut engine = table(
        150,
        &[index::TRANQUILITY],
        &[planar_void()],
        &[index::BAD_MOON],
    );
    cast_with_floating(&mut engine, P0, index::TRANQUILITY);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, P0, planar_void()).is_some());
    assert!(in_graveyard(&engine, P1, index::BAD_MOON).is_some());
    assert!(in_graveyard(&engine, P0, index::TRANQUILITY).is_some());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(P1))
            .is_empty()
    );
}

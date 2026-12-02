//! `cards/artifacts/mv_2/romulan_bird_of_prey.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn romulan_bird_of_prey() -> CardIndex {
    card_index("e614f97b-da8e-4569-9bdd-f76371c66836")
}

fn set_counters(engine: &mut Engine<RegistryLookup>, id: ObjectId, kind: CounterKind, n: u16) {
    let state = engine.dev_state_mut(PlayerId::new(0)).expect("harness");
    state.object_mut(id).expect("object").counters.set(kind, n);
    state.invalidate_projections();
    engine.refresh_offer();
}

/// Romulan Bird-of-Prey (e614f97b-da8e-4569-9bdd-f76371c66836) — {1}{U} Artifact — Spacecraft (4/4):
/// "Cloaking Device — As long as this Spacecraft isn't a creature, it has hexproof."
/// "Whenever you cast a noncreature spell, if this Spacecraft isn't a creature, put two charge counters on it."
/// "Station"
/// "8+ | Flying"
#[test]
fn romulan_bird_of_prey_cloaks_and_charges_off_noncreature_spells_until_station_eight() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[romulan_bird_of_prey(), island(), island(), island()])
        .hand(0, &[sol_ring(), darksteel_pendant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ship = on_battlefield(&engine, p0, romulan_bird_of_prey()).unwrap();
    set_counters(&mut engine, ship, CounterKind::Charge, 6);
    assert!(
        keywords(&engine, ship).contains(KeywordSet::HEXPROOF),
        "has hexproof while it isn't a creature"
    );

    // Cast Sol Ring (noncreature spell): puts 2 charge counters -> reaches 8!
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, sol_ring());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, ship, CounterKind::Charge), 8);
    assert!(
        engine
            .state()
            .object(ship)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );
    assert_eq!(pt(&engine, ship), (4, 4));
    assert!(keywords(&engine, ship).contains(KeywordSet::FLYING));
    assert!(
        !keywords(&engine, ship).contains(KeywordSet::HEXPROOF),
        "Cloaking Device turns off once stationed into a creature"
    );

    // Cast Darksteel Pendant now that Bird-of-Prey IS a creature: intervening-if stops counter trigger!
    cast_from_hand(&mut engine, p0, darksteel_pendant());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        counters_on(&engine, ship, CounterKind::Charge),
        8,
        "does not gain charge counters from noncreature spells once it is a creature"
    );
}

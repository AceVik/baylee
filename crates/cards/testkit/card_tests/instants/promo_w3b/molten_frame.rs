//! `Molten Frame` — `{1}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn molten_frame() -> CardIndex {
    card_index("7c72df45-c3bd-4fb9-8365-5a5639566742")
}

/// Oracle: "Destroy target artifact creature.
/// Cycling {2} ({2}, Discard this card: Draw a card.)"
#[test]
fn molten_frame_destroys_only_artifact_creatures_and_cycles_for_two() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[molten_frame(), molten_frame()])
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .battlefield(1, &[index::MEMNITE, index::GRIZZLY_BEARS, sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let memnite = on_battlefield(&engine, p1, index::MEMNITE).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();

    // Cast first Molten Frame targeting Memnite: excludes non-artifact creature and non-creature artifact.
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, molten_frame());
    let options = aim_at(&mut engine, p0, memnite);
    assert!(options.contains(&memnite));
    assert!(!options.contains(&bears), "non-artifact creature excluded");
    assert!(!options.contains(&ring), "non-creature artifact excluded");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::zone_of(&engine, memnite), Zone::Graveyard);

    // Cycle second Molten Frame for {2}.
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    let mf2 = in_hand(&engine, p0, molten_frame()).unwrap();
    let ab = partials_w1b_kit::offered(&engine, mf2)[0];
    partials_w1b_kit::activate_object(&mut engine, p0, mf2, ab);
    assert_eq!(partials_w1b_kit::zone_of(&engine, mf2), Zone::Graveyard);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );
}

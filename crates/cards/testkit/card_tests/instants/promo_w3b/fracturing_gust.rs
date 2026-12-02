//! `Fracturing Gust` — `{2}{G/W}{G/W}{G/W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fracturing_gust() -> CardIndex {
    card_index("011d4f47-c6fd-434b-98f2-2f558fbff40b")
}

/// Oracle: "Destroy all artifacts and enchantments. You gain 2 life for each
/// permanent destroyed this way."
#[test]
fn fracturing_gust_destroys_artifacts_and_enchantments_and_gains_two_life_per_destroyed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[fracturing_gust()])
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                plains(),
                plains(),
                plains(),
                index::SOL_RING,
                index::DARKSTEEL_CITADEL,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::MEMNITE, index::GLORIOUS_ANTHEM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p0, index::SOL_RING).unwrap();
    let citadel = on_battlefield(&engine, p0, index::DARKSTEEL_CITADEL).unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let memnite = on_battlefield(&engine, p1, index::MEMNITE).unwrap();
    let anthem = on_battlefield(&engine, p1, index::GLORIOUS_ANTHEM).unwrap();

    cast_from_hand(&mut engine, p0, fracturing_gust());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, ring), Zone::Graveyard);
    assert_eq!(partials_w1b_kit::zone_of(&engine, memnite), Zone::Graveyard);
    assert_eq!(partials_w1b_kit::zone_of(&engine, anthem), Zone::Graveyard);
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, citadel),
        Zone::Battlefield,
        "indestructible Darksteel Citadel was not destroyed"
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears),
        Zone::Battlefield,
        "non-artifact non-enchantment creature unaffected"
    );
    // 3 permanents actually destroyed (Sol Ring, Memnite, Glorious Anthem) * 2 = 6 life.
    assert_eq!(life_of(&engine, p0), 26);
    assert_eq!(life_of(&engine, p1), 20);
}

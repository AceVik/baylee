//! `Dark Temper` — `{2}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dark_temper() -> CardIndex {
    card_index("3a0ea41e-b4f5-4aa1-9f7a-158485313c64")
}

/// Oracle: "Dark Temper deals 2 damage to target creature. If you control a black
/// permanent, destroy that creature instead."
#[test]
fn dark_temper_deals_two_without_black_permanent_and_destroys_with_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[dark_temper(), dark_temper(), index::SCATHE_ZOMBIES])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT, index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();

    // Without a black permanent (Swamp is colorless!), deals 2 damage -> 3/3 Hill Giant survives.
    cast_from_hand(&mut engine, p0, dark_temper());
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Battlefield);
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 2);

    // Cast a black permanent (Scathe Zombies), then cast second Dark Temper on 6/4 Craw Wurm:
    // Craw Wurm is destroyed directly instead of taking 2 damage.
    cast_from_hand(&mut engine, p0, index::SCATHE_ZOMBIES);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, index::SCATHE_ZOMBIES).is_some());

    cast_from_hand(&mut engine, p0, dark_temper());
    aim_at(&mut engine, p0, wurm);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, wurm),
        Zone::Graveyard,
        "controlling a black permanent destroys 6/4 Craw Wurm instead of 2 damage"
    );
}

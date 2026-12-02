//! `Drag Down` — `{2}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn drag_down() -> CardIndex {
    card_index("30e397e9-a705-4484-8387-04fb84010b2d")
}

/// Oracle: "Domain — Target creature gets -1/-1 until end of turn for each basic
/// land type among lands you control."
#[test]
fn drag_down_scales_minus_one_minus_one_by_domain_count_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    // Two Swamps + Bayou + Volcanic Island = 4 basic land types (Swamp, Forest, Island, Mountain),
    // plus Darksteel Citadel (no basic land type) still gives Domain = 4.
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[drag_down()])
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                index::BAYOU,
                index::VOLCANIC_ISLAND,
                index::DARKSTEEL_CITADEL,
            ],
        )
        .battlefield(1, &[index::CRAW_WURM, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Wait: -4/-4 kills 6/4 Craw Wurm; let's target 6/4 Craw Wurm in a 3-type board or target CRAW_WURM here
    // to verify Domain = 4 kills toughness 4, AND run a 2-type board to verify survival + EOT wear-off!
    cast_from_hand(&mut engine, p0, drag_down());
    aim_at(&mut engine, p0, wurm);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, wurm),
        Zone::Graveyard,
        "4 distinct basic land types give -4/-4, killing 6/4 Craw Wurm"
    );
    assert_eq!(pt(&engine, giant), (3, 3));

    // Domain = 2 (Swamp + Taiga? No, Swamp + Mountain + Forest = 3, or Swamp + Bayou = 2 -> -2/-2 on 3/3 Hill Giant).
    let mut engine2 = Duel::new(SEED, swamp())
        .hand(0, &[drag_down()])
        .battlefield(0, &[swamp(), index::BAYOU, index::SOL_RING])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine2);
    reach_main_phase(&mut engine2, p0);

    let giant2 = on_battlefield(&engine2, p1, index::HILL_GIANT).unwrap();
    cast_from_hand(&mut engine2, p0, drag_down());
    aim_at(&mut engine2, p0, giant2);
    pass_until(&mut engine2, stack_is_empty);

    assert_eq!(
        pt(&engine2, giant2),
        (1, 1),
        "Swamp + Bayou (Swamp, Forest) = 2 basic land types -> -2/-2 on 3/3 Hill Giant"
    );

    reach_their_main_phase(&mut engine2, p1);
    assert_eq!(pt(&engine2, giant2), (3, 3));
}

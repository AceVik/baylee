//! `Consign to Dream` — `{2}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn consign_to_dream() -> CardIndex {
    card_index("624bdbfb-b611-43b6-a3c5-cc8b11dbfaae")
}

/// Oracle: "Return target permanent to its owner's hand. If that permanent is red
/// or green, put it on top of its owner's library instead."
#[test]
fn consign_to_dream_bounces_non_rg_permanent_to_hand_and_tucks_red_or_green_on_top() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[consign_to_dream(), consign_to_dream()])
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .battlefield(1, &[index::ELITE_VANGUARD, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let lib_before = library_size(&engine, p1);

    // Target white permanent -> returned to P1's hand, not library.
    cast_from_hand(&mut engine, p0, consign_to_dream());
    aim_at(&mut engine, p0, vanguard);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, vanguard), Zone::Hand);
    assert_eq!(library_size(&engine, p1), lib_before);

    // Target green permanent -> put on top of P1's library instead.
    cast_from_hand(&mut engine, p0, consign_to_dream());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Library);
    let lib = partials_w1b_kit::library_of(&engine, p1);
    assert_eq!(lib.len(), lib_before + 1);
    assert_eq!(*lib.last().unwrap(), bears);
}

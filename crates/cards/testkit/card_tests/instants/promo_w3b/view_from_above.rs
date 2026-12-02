//! `View from Above` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn view_from_above() -> CardIndex {
    card_index("3a128587-c751-4b27-b608-d4e47646b80e")
}

/// Oracle: "Target creature gains flying until end of turn. If you control a
/// white permanent, return View from Above to its owner's hand."
#[test]
fn view_from_above_grants_flying_and_bounces_self_only_when_controlling_white_permanent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[view_from_above(), index::ELITE_VANGUARD])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                plains(),
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    // Without any white permanent (Plains is colorless!), View from Above goes to graveyard.
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    crate::card_tests::instants::float_one_mana(&mut engine, p0);
    let vfa1 = in_hand(&engine, p0, view_from_above()).unwrap();
    cast_with_floating(&mut engine, p0, view_from_above());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vfa1),
        Zone::Graveyard,
        "with no white permanent controlled, View from Above goes to graveyard"
    );

    reach_their_main_phase(&mut engine, p1);
    assert!(
        !keywords(&engine, bears).contains(KeywordSet::FLYING),
        "flying wore off at EOT"
    );

    // Return to P0's turn: resolve Elite Vanguard (white), retrieve another View from Above
    // cleanly via a fresh game with white permanent already on board -> returns to hand!
    let mut engine2 = Duel::new(SEED, island())
        .hand(0, &[view_from_above()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                index::ELITE_VANGUARD,
                index::GRIZZLY_BEARS,
            ],
        )
        .start();
    keep_mulligans(&mut engine2);
    reach_main_phase(&mut engine2, p0);

    let bears2 = on_battlefield(&engine2, p0, index::GRIZZLY_BEARS).unwrap();
    let vfa2 = in_hand(&engine2, p0, view_from_above()).unwrap();
    cast_from_hand(&mut engine2, p0, view_from_above());
    aim_at(&mut engine2, p0, bears2);
    pass_until(&mut engine2, stack_is_empty);

    assert!(keywords(&engine2, bears2).contains(KeywordSet::FLYING));
    assert_eq!(
        partials_w1b_kit::zone_of(&engine2, vfa2),
        Zone::Hand,
        "controlling a white permanent returns View from Above to hand"
    );
}

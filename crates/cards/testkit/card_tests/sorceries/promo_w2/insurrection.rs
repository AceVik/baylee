//! `Insurrection` (`ONS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, ids::Defender};

fn insurrection() -> CardIndex {
    card_index("7f7c204f-be1a-47e4-91c6-ba6f906d9012")
}

/// `Insurrection` untaps all creatures, steals every opponent's creatures
/// until end of turn, and grants haste until end of turn to all creatures
/// (including your own summoning-sick creatures), expiring cleanly at cleanup.
#[test]
fn insurrection_untaps_steals_grants_haste_and_returns_at_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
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
                mountain(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[insurrection(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Advance to P1's combat and have Hill Giant attack so it is tapped on P0's turn 2.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(opp_giant, Defender::Player(p0))],
            },
        )
        .unwrap();
    reach_their_main_phase(&mut engine, p0);

    assert!(
        is_tapped(&engine, opp_giant),
        "opponent's Hill Giant is tapped from attacking"
    );

    // Cast a fresh summoning-sick Grizzly Bears on P0's board.
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, index::GRIZZLY_BEARS);
    pass_until(&mut engine, |e| at_rest(e, p0));
    let own_bear = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    // Cast Insurrection with the 8 Mountains.
    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| mountains.contains(&id));
    cast_with_floating(&mut engine, p0, insurrection());
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(!is_tapped(&engine, opp_giant), "Hill Giant was untapped");
    assert_eq!(engine.state().object(opp_giant).unwrap().controller, p0);
    assert!(keywords(&engine, opp_giant).contains(KeywordSet::HASTE));
    assert!(
        keywords(&engine, own_bear).contains(KeywordSet::HASTE),
        "own summoning-sick creature also gains haste"
    );

    // Attack P1 with both the stolen Hill Giant (3) and freshly-cast Bear (2) = 5 damage.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (opp_giant, Defender::Player(p1)),
                    (own_bear, Defender::Player(p1)),
                ],
            },
        )
        .unwrap();
    reach_their_main_phase(&mut engine, p1);

    assert_eq!(life_of(&engine, p1), 15);
    assert_eq!(
        engine.state().object(opp_giant).unwrap().controller,
        p1,
        "control returned at end of turn"
    );
    assert!(!keywords(&engine, opp_giant).contains(KeywordSet::HASTE));
    assert!(!keywords(&engine, own_bear).contains(KeywordSet::HASTE));
}

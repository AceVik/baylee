//! `cards/creatures/promo_w3/frontline_strategist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn frontline_strategist() -> CardIndex {
    card_index("6e202114-48f3-46d2-bc54-df766d149d9d")
}

/// Frontline Strategist ({W} 1/1 Human Soldier):
/// "Morph {W}"
/// "When this creature is turned face up, prevent all combat damage
/// non-Soldier creatures would deal this turn."
#[test]
fn frontline_strategist_morph_prevents_combat_damage_from_non_soldiers_only() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[frontline_strategist()],
        &[],
    );
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    // Cast Frontline Strategist face down for {3}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, frontline_strategist());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let strategist = lk::obj(&e, lk::P0, frontline_strategist());
    assert!(
        e.state()
            .object(strategist)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, strategist), (2, 2));

    // Pass to P0's next turn so Strategist is no longer summoning sick.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    // Attack with both the face-down Strategist and Grizzly Bears (non-Soldier).
    let _offer = lk::attack(&mut e, &[strategist, bear]);
    lk::block(&mut e, &[]);

    // Before combat damage, turn Strategist face up for {W} and settle its trigger.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: strategist,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("turn Frontline Strategist face up for {W}");
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(
        !e.state()
            .object(strategist)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, strategist), (1, 1));

    // Combat damage: Bear (non-Soldier) is prevented; Strategist (Soldier) deals 1.
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P1),
        19,
        "only the 1/1 Soldier dealt combat damage; 2/2 Bear was prevented"
    );
}

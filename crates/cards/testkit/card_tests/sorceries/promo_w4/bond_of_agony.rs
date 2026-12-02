//! `cards/sorceries/promo_w4/bond_of_agony.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "8e7bd5ae-005a-47d8-90bc-69f48cd8793d"
fn bond_of_agony() -> CardIndex {
    card_index("8e7bd5ae-005a-47d8-90bc-69f48cd8793d")
}

/// `Bond of Agony` (`{X}{B}`): pays X life as an additional cost (capped by
/// your life total) and causes each other player to lose X life on resolution.
#[test]
fn bond_of_agony_pays_x_life_as_cost_and_drains_each_other_player() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp()])
        .hand(0, &[bond_of_agony()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, bond_of_agony());
    let Pending::ChooseNumber { player, max, .. } = engine.pending().clone() else {
        panic!("expected ChooseNumber for X, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(max, 4, "5 floating mana allows at most X = 4");

    engine.apply(p0, PlayerAction::ChooseNumber(4)).unwrap();
    assert_eq!(
        engine.state().players[0].life,
        16,
        "caster paid 4 life as an additional cost on cast"
    );
    assert_eq!(
        engine.state().players[1].life,
        20,
        "opponent has not lost life before resolution"
    );

    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().players[0].life,
        16,
        "caster does not lose life again on resolution"
    );
    assert_eq!(
        engine.state().players[1].life,
        16,
        "opponent lost 4 life on resolution"
    );

    // Life total caps X even when more mana is available.
    let mut low_life = Duel::new(SEED, swamp())
        .life(0, 3)
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp(), swamp()])
        .hand(0, &[bond_of_agony()])
        .start();
    keep_mulligans(&mut low_life);
    reach_main_phase(&mut low_life, p0);

    tap_all_mana(&mut low_life, p0);
    cast_with_floating(&mut low_life, p0, bond_of_agony());
    let Pending::ChooseNumber { max, .. } = low_life.pending().clone() else {
        panic!("expected ChooseNumber for X, got {:?}", low_life.pending());
    };
    assert_eq!(
        max, 3,
        "X is capped by caster's 3 life even with 6 mana floating"
    );
}

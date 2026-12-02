//! Behavioral test for `cards/enchantments/auras/mv_3/fallen_ideal.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fallen_ideal() -> CardIndex {
    card_index("4b8183e6-4ff2-4254-9ee0-0ebbf8cef4a3")
}

#[test]
fn fallen_ideal_grants_flying_sacrifice_pump_and_returns_from_graveyard_to_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[swamp(), swamp(), swamp(), grizzly_bears(), llanowar_elves()],
        )
        .hand(0, &[fallen_ideal()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    cast_aura_on(&mut engine, p0, fallen_ideal(), bears);
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));

    // Activate granted "Sacrifice a creature: +2/+1 until end of turn" on Bears.
    let sac_idx = granted_ability_on(&engine, bears).expect("granted sacrifice pump");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: bears,
                ability_index: sac_idx,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, llanowar_elves()).is_some());
    assert_eq!(
        pt(&engine, bears),
        (4, 3),
        "Bears gets +2/+1 until end of turn"
    );

    // Killing Bears puts Fallen Ideal in graveyard -> dies trigger returns it to P0's hand.
    bury(&mut engine, &[bears]);
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_hand(&engine, p0, fallen_ideal()).is_some(),
        "Fallen Ideal returned to owner's hand after dying"
    );
}

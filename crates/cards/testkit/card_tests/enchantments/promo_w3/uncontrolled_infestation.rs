//! `cards/2003/src/scg/uncontrolled_infestation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn uncontrolled_infestation() -> CardIndex {
    card_index("1de91c79-e9e6-4e37-98ff-ed92fc89d4bc")
}

/// `Uncontrolled Infestation` ({1}{R}, Enchantment — Aura):
/// Enchants only nonbasic lands (`Badlands` offered, `Mountain` excluded) and
/// destroys enchanted land whenever it becomes tapped.
#[test]
fn uncontrolled_infestation_enchants_nonbasic_only_and_destroys_when_tapped() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain()])
        .battlefield(1, &[badlands(), mountain()])
        .hand(0, &[uncontrolled_infestation()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_badlands = on_battlefield(&engine, p1, badlands()).unwrap();
    let p1_mtn = on_battlefield(&engine, p1, mountain()).unwrap();

    cast_from_hand(&mut engine, p0, uncontrolled_infestation());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&p1_badlands));
    assert!(!options.contains(&p1_mtn), "basic lands cannot be targeted");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_badlands],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P1 taps Badlands for mana -> BecomesTapped trigger destroys Badlands!
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: p1_badlands,
                ability_index: 0,
            },
        )
        .unwrap();
    if let Pending::ChooseColor { options, .. } = engine.pending().clone() {
        engine
            .apply(p1, PlayerAction::ChooseColor(options[0]))
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, badlands()).is_some());
    assert!(in_graveyard(&engine, p0, uncontrolled_infestation()).is_some());
}

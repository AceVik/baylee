//! Behavioral test for `cards/enchantments/auras/mv_2/aspect_of_mongoose.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aspect_of_mongoose() -> CardIndex {
    card_index("dcc55415-216e-4e18-83d6-43f301359f84")
}

#[test]
fn aspect_of_mongoose_grants_shroud_and_returns_from_graveyard_to_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), grizzly_bears()])
        .hand(0, &[aspect_of_mongoose(), giant_growth()])
        .battlefield(1, &[mountain(), forest(), forest()])
        .hand(1, &[lightning_bolt(), naturalize()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let aspect = cast_aura_on(&mut engine, p0, aspect_of_mongoose(), bears);
    assert!(
        keywords(&engine, bears).contains(KeywordSet::SHROUD),
        "enchanted creature has shroud"
    );

    // Controller cannot target shrouded Bears with Giant Growth; cast and verify Bears isn't legal.
    let growth = in_hand(&engine, p0, giant_growth()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(
        !priority_offer(&engine).castable.contains(&growth),
        "Giant Growth has no non-shroud target so it cannot be cast"
    );

    // Opponent cannot target shrouded Bears with Lightning Bolt either (only players are legal).
    next_turn_main(&mut engine, p1);
    let p1_mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    tap_mana_where(&mut engine, p1, |id| id == p1_mtn);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target prompt for Lightning Bolt");
    };
    assert!(
        !options.contains(&bears),
        "shroud prevents opponent from targeting enchanted creature"
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // When Aspect of Mongoose is put into the graveyard from the battlefield, it returns to hand.
    cast_from_hand(&mut engine, p1, naturalize());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![aspect],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_hand(&engine, p0, aspect_of_mongoose()).is_some(),
        "Aspect of Mongoose returned to owner's hand after dying"
    );
    assert!(
        !keywords(&engine, bears).contains(KeywordSet::SHROUD),
        "Bears no longer has shroud after Aspect left"
    );
}

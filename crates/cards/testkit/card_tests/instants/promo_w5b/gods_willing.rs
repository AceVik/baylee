//! `Gods Willing` — `{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn gods_willing() -> CardIndex {
    card_index("48e603a2-b965-4fbc-ad57-4388bce5ac8b")
}

/// Oracle: "Target creature you control gains protection from the color of your choice until end of turn.
/// Scry 1."
#[test]
fn gods_willing_grants_color_protection_until_eot_and_scries_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[gods_willing()])
        .hand(1, &[lightning_bolt()])
        .battlefield(0, &[plains(), index::GRIZZLY_BEARS])
        .battlefield(1, &[mountain(), index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let top = *partials_w1b_kit::library_of(&engine, p0).last().unwrap();
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_van = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    cast_from_hand(&mut engine, p0, gods_willing());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![bears]);
    assert!(!options.contains(&opp_van));
    aim_at(&mut engine, p0, bears);

    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseColor { .. } => Some(PlayerAction::ChooseColor(ManaColor::Red)),
        Pending::Arrange { cards, piles, .. } => {
            assert_eq!(*piles, scry_piles(1));
            Some(look_answer(cards, &[top]))
        }
        _ => None,
    });

    assert_eq!(
        partials_w1b_kit::library_of(&engine, p0).first().copied(),
        Some(top)
    );

    partials_w1b_kit::let_the_engine_step(&mut engine);
    let mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(!options.contains(&bears));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
}

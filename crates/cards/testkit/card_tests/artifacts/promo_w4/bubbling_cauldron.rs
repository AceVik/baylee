//! `cards/artifacts/.../bubbling_cauldron.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bubbling_cauldron() -> CardIndex {
    card_index("ca9dde44-fdee-4bc1-a2ea-ef171737b9e4")
}

fn festering_newt() -> CardIndex {
    card_index("5887922e-d1fb-44e2-9498-2065ce8ac870")
}

/// `{1}, {T}`, Sacrifice a creature gains 4 life; sacrificing a Festering
/// Newt drains each opponent for 4 and gains life equal to the life lost.
#[test]
fn bubbling_cauldron_sacrifices_creature_or_festering_newt() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                bubbling_cauldron(),
                bubbling_cauldron(),
                gray_ogre(),
                festering_newt(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cauldrons = all_on_battlefield(&engine, p0, bubbling_cauldron());
    let first = cauldrons[0];
    let second = cauldrons[1];
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let newt = on_battlefield(&engine, p0, festering_newt()).expect("Festering Newt on board");

    // First Cauldron: ability 0 sacrifices any creature for 4 life (no opp drain).
    let one_plains = lands_of(&engine, p0)[0];
    tap_mana_where(&mut engine, p0, |id| id == one_plains);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: first,
                ability_index: 0,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(ogre).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().players[0].life, 24);
    assert_eq!(engine.state().players[1].life, 20);

    // Second Cauldron: ability 1 sacrifices Festering Newt for 4 drain & 4 life gain.
    tap_all_mana(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: second,
                ability_index: 1,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![newt],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(newt).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().players[0].life, 28);
    assert_eq!(engine.state().players[1].life, 16);
}

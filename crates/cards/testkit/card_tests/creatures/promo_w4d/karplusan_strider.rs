#[allow(clippy::wildcard_imports)]
use super::*;

fn karplusan_strider() -> CardIndex {
    card_index("f2074c37-6e76-4460-9666-010c7f38ae66")
}

#[test]
fn karplusan_strider_cannot_be_targeted_by_blue_or_black_spells() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[karplusan_strider(), grizzly_bears(), forest()])
        .battlefield(
            1,
            &[
                prodigal_sorcerer(),
                island(),
                plains(),
                swamp(),
                mountain(),
                mountain(),
            ],
        )
        .hand(1, &[unsummon(), vindicate(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let strider = on_battlefield(&engine, p0, karplusan_strider()).expect("Karplusan Strider out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let p0_forest = on_battlefield(&engine, p0, forest()).expect("Forest out");

    tap_all_mana(&mut engine, p1);

    cast_with_floating(&mut engine, p1, unsummon());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Unsummon");
    };
    assert!(!options.contains(&strider) && options.contains(&bear));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p1, vindicate());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Vindicate");
    };
    assert!(!options.contains(&strider) && options.contains(&p0_forest));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![p0_forest],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Lightning Bolt");
    };
    assert!(options.contains(&strider));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![strider],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, karplusan_strider()).is_some());

    activate(&mut engine, p1, prodigal_sorcerer(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Prodigal Sorcerer");
    };
    assert!(options.contains(&strider));
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![strider],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, karplusan_strider()).is_some());
}

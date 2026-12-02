#[allow(clippy::wildcard_imports)]
use super::*;

fn kitsune_bonesetter() -> CardIndex {
    card_index("a64684bc-61b2-4261-8749-fc8cae9e2fd5")
}

#[test]
fn kitsune_bonesetter_prevents_damage_only_when_controller_has_more_cards_in_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[kitsune_bonesetter(), grizzly_bears()])
        .battlefield(1, &[mountain()])
        .hand(0, &[plains(), plains()])
        .hand(1, &[plains(), mountain(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let setter = on_battlefield(&engine, p0, kitsune_bonesetter()).expect("Bonesetter out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    assert_eq!(pt(&engine, setter), (0, 1));

    // When p0 has <= cards than p1, the activation is not offered.
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal.abilities.contains(&(setter, 0)),
        "cannot activate while hand size is not greater than opponent's"
    );

    // Move p1's lands to graveyard so p0 has strictly more cards in hand (2 vs 1).
    hand_to_graveyard(&mut engine, p1, plains());
    hand_to_graveyard(&mut engine, p1, mountain());

    activate(&mut engine, p0, kitsune_bonesetter(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets");
    };
    assert!(options.contains(&bear));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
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

    assert!(
        on_battlefield(&engine, p0, grizzly_bears()).is_some(),
        "next 3 damage prevented so Grizzly Bears survived Lightning Bolt"
    );
}

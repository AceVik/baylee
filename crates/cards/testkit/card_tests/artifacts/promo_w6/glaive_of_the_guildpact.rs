//! Glaive of the Guildpact behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn glaive_of_the_guildpact() -> CardIndex {
    card_index("178a1b0b-30af-4afd-8976-4a0e2133007a")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

fn azorius_guildgate() -> CardIndex {
    card_index("ad1712d8-809f-410c-8b91-ffe6fb8a69a1")
}

fn simic_guildgate() -> CardIndex {
    card_index("e8705df9-6439-4930-91b6-229f818559af")
}

#[test]
fn glaive_of_the_guildpact_scales_with_gates_and_grants_vigilance_and_menace() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                glaive_of_the_guildpact(),
                benalish_hero(),
                azorius_guildgate(),
                simic_guildgate(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[ornithopter(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let blockers = all_on_battlefield(&engine, p1, ornithopter());
    assert_eq!(blockers.len(), 2);

    let pay_lands: Vec<ObjectId> = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| pay_lands.contains(&id));
    activate(&mut engine, p0, glaive_of_the_guildpact(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        pt(&engine, hero),
        (3, 1),
        "1/1 + 2/0 for 2 controlled Gates"
    );
    assert!(keywords(&engine, hero).contains(KeywordSet::VIGILANCE.union(KeywordSet::MENACE)));

    let _ = attack_and_collect_blocks(&mut engine, hero, p1);
    assert!(!is_tapped(&engine, hero), "vigilance keeps Hero untapped");

    // Menace rejects blocking with a single creature, accepts blocking with two.
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(blockers[0], hero)],
                },
            )
            .is_err(),
        "single blocker violates menace"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(blockers[0], hero), (blockers[1], hero)],
            },
        )
        .expect("two blockers satisfy menace");
}

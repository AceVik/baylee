use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

#[test]
fn cinder_crawler_can_activate_after_its_last_blocker_dies() {
    let crawler_card = card_index("3850479f-1c1e-4a72-ae47-6da2997202e2");
    let (attacker, defender) = (lk::P0, lk::P1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[crawler_card, mountain(), mountain()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, attacker);

    let crawler = lk::obj(&engine, attacker, crawler_card);
    let blocker = lk::obj(&engine, defender, grizzly_bears());
    kit::declare_attack(&mut engine, &[crawler], defender);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            defender,
            PlayerAction::DeclareBlockers {
                blockers: vec![(blocker, crawler)],
            },
        )
        .unwrap();
    tap_all_mana(&mut engine, attacker);
    lk::cast_at(&mut engine, attacker, lightning_bolt(), &[blocker], &[]);
    assert_eq!(
        in_graveyard(&engine, defender, grizzly_bears()),
        Some(blocker)
    );

    assert!(lk::offered(&engine, crawler_card, attacker, 0));
    kit::activate_object(&mut engine, attacker, crawler, 0);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(pt(&engine, crawler), (2, 2));

    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, defender), 20);
}

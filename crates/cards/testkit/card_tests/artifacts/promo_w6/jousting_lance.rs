//! Jousting Lance behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn jousting_lance() -> CardIndex {
    card_index("ab747483-2aa1-4b25-b2fa-cf7372a1b1dc")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn jousting_lance_pumps_and_grants_first_strike_only_during_your_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                jousting_lance(),
                benalish_hero(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, jousting_lance(), 0);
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

    assert_eq!(pt(&engine, hero), (3, 1));
    assert!(
        keywords(&engine, hero).contains(KeywordSet::FIRST_STRIKE),
        "first strike active during your turn"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, hero), (3, 1), "+2/+0 persists on opponent turn");
    assert!(
        !keywords(&engine, hero).contains(KeywordSet::FIRST_STRIKE),
        "first strike ends on opponent turn"
    );
}

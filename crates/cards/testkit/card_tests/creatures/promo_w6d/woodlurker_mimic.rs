//! Behavioral tests for Woodlurker Mimic.

#[allow(clippy::wildcard_imports)]
use super::*;

fn woodlurker_mimic() -> CardIndex {
    card_index("5f4ddd52-4940-4557-8531-40c66857d4cd")
}

fn rendclaw_trow() -> CardIndex {
    card_index("86177c7e-a6eb-448b-baf8-aedd06f0a2f3")
}

#[test]
fn woodlurker_mimic_requires_both_black_and_green_spell_to_become_4_5_wither() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[woodlurker_mimic(), swamp(), forest(), forest(), forest()],
        )
        .hand(0, &[llanowar_elves(), dark_ritual(), rendclaw_trow()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mimic = on_battlefield(&engine, p0, woodlurker_mimic()).expect("mimic on board");
    assert_eq!(pt(&engine, mimic), (2, 1));
    assert!(!keywords(&engine, mimic).contains(KeywordSet::WITHER));

    // Mono-green (Llanowar Elves) does not trigger.
    let fsts = all_on_battlefield(&engine, p0, forest());
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: fsts[0] })
        .unwrap();
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, mimic), (2, 1));
    assert!(!keywords(&engine, mimic).contains(KeywordSet::WITHER));

    // Mono-black (Dark Ritual) does not trigger, and floats {B}{B}{B} for Rendclaw Trow.
    let swp = on_battlefield(&engine, p0, swamp()).expect("swamp on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: swp })
        .unwrap();
    cast_with_floating(&mut engine, p0, dark_ritual());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, mimic), (2, 1));
    assert!(!keywords(&engine, mimic).contains(KeywordSet::WITHER));

    // Black+green spell (Rendclaw Trow) triggers 4/5 base P/T and Wither until end of turn.
    cast_with_floating(&mut engine, p0, rendclaw_trow());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, mimic), (4, 5));
    assert!(keywords(&engine, mimic).contains(KeywordSet::WITHER));

    pass_until(&mut engine, |e| e.state().turn.number >= 2);
    assert_eq!(pt(&engine, mimic), (2, 1));
    assert!(!keywords(&engine, mimic).contains(KeywordSet::WITHER));
}

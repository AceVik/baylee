//! Tests for `Elemental Mastery` (`4234f07e-583f-40db-8b47-7e16c7316e19`).
use super::*;
use baylee_core::generated::subtypes;

fn elemental_mastery() -> CardIndex {
    card_index("4234f07e-583f-40db-8b47-7e16c7316e19")
}

#[test]
fn elemental_mastery_creates_haste_tokens_and_exiles_them_at_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(523, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                coral_commando(),
            ],
        )
        .hand(0, &[elemental_mastery()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let commando = on_battlefield(&engine, p0, coral_commando()).unwrap();
    w5_cast_aura(&mut engine, p0, elemental_mastery(), commando);

    w5_activate_granted(&mut engine, p0, commando);
    pass_until(&mut engine, stack_is_empty);

    let tokens = w5_tokens(&engine, p0, subtypes::creature::ELEMENTAL);
    assert_eq!(tokens.len(), 3);
    for &tok in &tokens {
        assert_eq!(pt(&engine, tok), (1, 1));
        assert!(keywords(&engine, tok).contains(KeywordSet::HASTE));
    }

    attack_with_all(&mut engine, &tokens, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 17);

    reach_their_main_phase(&mut engine, p1);
    assert!(w5_tokens(&engine, p0, subtypes::creature::ELEMENTAL).is_empty());
}

//! Tests for `Splinter Twin` (`2df3187b-4b91-4de9-9b26-d48a30700cec`).
use super::*;
use baylee_core::generated::subtypes;

fn splinter_twin() -> CardIndex {
    card_index("2df3187b-4b91-4de9-9b26-d48a30700cec")
}

#[test]
fn splinter_twin_creates_haste_copy_and_exiles_at_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(646, mountain())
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
        .hand(0, &[splinter_twin()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let commando = on_battlefield(&engine, p0, coral_commando()).unwrap();
    w6_cast_aura(&mut engine, p0, splinter_twin(), commando);

    w6_activate_granted(&mut engine, p0, commando);
    pass_until(&mut engine, stack_is_empty);

    let tokens = w6_tokens(&engine, p0, subtypes::creature::MERFOLK);
    assert_eq!(tokens.len(), 1);
    let tok = tokens[0];
    assert_eq!(pt(&engine, tok), (3, 2));
    assert!(keywords(&engine, tok).contains(KeywordSet::HASTE));

    attack_with_all(&mut engine, &[tok], p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 17);

    reach_their_main_phase(&mut engine, p1);
    assert!(w6_tokens(&engine, p0, subtypes::creature::MERFOLK).is_empty());
}

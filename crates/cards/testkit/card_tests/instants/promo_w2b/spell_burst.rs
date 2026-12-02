//! `cards/instants/promo_w2b/spell_burst.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn spell_burst() -> CardIndex {
    card_index("141d9b88-5326-4e3d-8f16-5293246fab88")
}

#[test]
fn spell_burst_counters_exact_mana_value_x_and_buyback_returns_to_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[spell_burst()],
        &[llanowar_elves(), grizzly_bears()],
    );
    reach_their_main_phase(&mut engine, lk::P1);

    // P1 casts Llanowar Elves (MV 1); P0 counters with X = 1 + Buyback {3} ({4}{U} total).
    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut engine, lk::P1, llanowar_elves());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let mv1_spell = on_stack(&engine, llanowar_elves()).unwrap();

    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut engine, lk::P0, spell_burst());
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::YesNo {
                prompt: YesNoPrompt::Buyback { .. },
                ..
            } => answer_buyback(&mut engine, lk::P0, true),
            Pending::ChooseNumber { .. } => {
                engine.apply(lk::P0, PlayerAction::ChooseNumber(1)).unwrap();
            }
            Pending::ChooseTargets { options, .. } => {
                assert_eq!(options, vec![mv1_spell]);
                lk::aim(&mut engine, &[mv1_spell], &[]);
            }
            _ => break,
        }
    }
    pass_until(&mut engine, |e| at_rest(e, lk::P1));
    assert!(in_graveyard(&engine, lk::P1, llanowar_elves()).is_some());
    assert!(
        in_hand(&engine, lk::P0, spell_burst()).is_some(),
        "buyback returned Spell Burst to hand"
    );

    // P1 casts Grizzly Bears (MV 2); P0 casts Spell Burst without buyback for X = 2 ({2}{U}).
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let mv2_spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut engine, lk::P0, spell_burst());
    for _ in 0..6 {
        match engine.pending().clone() {
            Pending::YesNo {
                prompt: YesNoPrompt::Buyback { .. },
                ..
            } => answer_buyback(&mut engine, lk::P0, false),
            Pending::ChooseNumber { .. } => {
                engine.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
            }
            Pending::ChooseTargets { options, .. } => {
                assert_eq!(options, vec![mv2_spell]);
                lk::aim(&mut engine, &[mv2_spell], &[]);
            }
            _ => break,
        }
    }
    pass_until(&mut engine, |e| at_rest(e, lk::P1));
    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P0, spell_burst()).is_some());
}

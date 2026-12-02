//! `cards/instants/promo_w1b/laquatus_s_disdain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn laquatus_s_disdain() -> CardIndex {
    card_index("68f330ca-8279-46c5-900d-a9b443676104")
}

#[test]
fn laquatus_s_disdain_counters_graveyard_spell_only_and_draws() {
    let krosan_reclamation = card_index("e69252a6-8c27-4af9-8cbe-11eb416a6a46");
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[laquatus_s_disdain()],
        &[shock(), krosan_reclamation, grizzly_bears()],
    );
    let rec_id = hand_to_graveyard(&mut engine, lk::P1, krosan_reclamation);
    let p1_bears = hand_to_graveyard(&mut engine, lk::P1, grizzly_bears());
    let p0_hand_before = engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len();

    reach_their_main_phase(&mut engine, lk::P1);

    // P1 casts Shock from hand, then holds priority? Actually cast Shock targeting P0, let P1 pass?
    // Wait: if P1 casts Shock and passes, P0 gets priority; instead float both and cast Flashback in response!
    // P1 casts Shock first, then casts Krosan Reclamation via Flashback while Shock is on stack.
    lk::float(
        &mut engine,
        lk::P1,
        &[(ManaColor::Red, 1), (ManaColor::Green, 2)],
    );
    cast_with_floating(&mut engine, lk::P1, shock());
    lk::aim(&mut engine, &[], &[lk::P0]);

    engine
        .apply(lk::P1, PlayerAction::CastSpell { card: rec_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine
            .apply(lk::P1, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    engine
        .apply(lk::P1, PlayerAction::ChoosePlayer(lk::P1))
        .unwrap();
    lk::aim(&mut engine, &[p1_bears], &[]);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let hand_spell = on_stack(&engine, shock()).unwrap();
    let gy_spell = on_stack(&engine, krosan_reclamation).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, lk::P0, laquatus_s_disdain());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected spell target choice");
    };
    assert!(options.contains(&gy_spell));
    assert!(
        !options.contains(&hand_spell),
        "spell cast from hand cannot be targeted"
    );
    lk::aim(&mut engine, &[gy_spell], &[]);
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    assert_eq!(lk::life(&engine, lk::P0), 18, "hand-cast Shock resolved");
    assert_eq!(kit::zone_of(&engine, p1_bears), Zone::Graveyard);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        p0_hand_before
    );
}

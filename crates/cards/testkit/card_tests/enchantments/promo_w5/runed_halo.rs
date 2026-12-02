//! Tests for `Runed Halo` (`14cefb15-d833-4c70-80c9-f2d34b6c846b`).
use super::*;

fn runed_halo() -> CardIndex {
    card_index("14cefb15-d833-4c70-80c9-f2d34b6c846b")
}

#[test]
fn runed_halo_prevents_damage_from_named_card_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(546, plains())
        .battlefield(0, &[plains(), plains()])
        .battlefield(1, &[grizzly_bears(), coral_commando()])
        .hand(0, &[runed_halo()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, runed_halo());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseCardName {
                card: grizzly_bears(),
                face: 0,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    reach_their_main_phase(&mut engine, p1);
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();
    attack_with_all(&mut engine, &[bears, commando], p0);
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Grizzly Bears damage is prevented, Coral Commando deals 3.
    assert_eq!(life_of(&engine, p0), 17);
}

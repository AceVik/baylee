//! Tests for `Volition Reins` (`bda496f9-5362-46f2-ad4f-cd96410c3c61`).
use super::*;

fn volition_reins() -> CardIndex {
    card_index("bda496f9-5362-46f2-ad4f-cd96410c3c61")
}

#[test]
fn volition_reins_steals_permanent_and_untaps_it_if_tapped() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(650, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .battlefield(1, &[prodigal_sorcerer()])
        .hand(0, &[volition_reins()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p1, prodigal_sorcerer()).unwrap();
    // Pass to P1's main so P1 taps Prodigal Sorcerer pinging P0, then P0 steals and untaps it!
    reach_their_main_phase(&mut engine, p1);
    activate(&mut engine, p1, prodigal_sorcerer(), 0);
    w6_aim_player(&mut engine, p1, p0);
    pass_until(&mut engine, stack_is_empty);
    assert!(
        engine
            .state()
            .object(tim)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );

    w6_advance_to_turn_main(&mut engine, 3, p0);
    w6_cast_aura(&mut engine, p0, volition_reins(), tim);

    let obj = engine.state().object(tim).unwrap();
    assert_eq!(obj.controller, p0);
    assert!(!obj.status.contains(Status::TAPPED));
}

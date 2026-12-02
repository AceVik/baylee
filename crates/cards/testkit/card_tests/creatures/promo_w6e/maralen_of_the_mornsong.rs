//! `crates/cards/sets/2008/src/mor/maralen_of_the_mornsong.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn maralen_of_the_mornsong() -> CardIndex {
    card_index("0b40032b-711d-499f-8bb9-87855f1fce9e")
}

#[test]
fn maralen_stops_draws_and_turns_draw_step_into_life_loss_tutor() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[maralen_of_the_mornsong()])
            .hand(0, &[counsel_of_the_soratami()]),
    );
    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, counsel_of_the_soratami());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(p0)).len(), 0);

    let opp_hand_before = e.state().zones.list(ZoneLocation::Hand(p1)).len();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    choose_objects(&mut e, p1, vec![options[0]]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(e.state().players[1].life, 17);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_hand_before + 1
    );
}

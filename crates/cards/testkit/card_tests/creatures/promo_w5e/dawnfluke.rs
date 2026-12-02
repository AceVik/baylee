//! `crates/cards/sets/2007/src/lrw/dawnfluke.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dawnfluke() -> CardIndex {
    card_index("9ca9168f-54cb-4091-b80c-7c264773c1a2")
}

#[test]
fn dawnfluke_evoke_flashes_in_and_prevents_next_three_damage() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .hand(0, &[dawnfluke()])
            .hand(1, &[lightning_bolt()]),
    );
    reach_their_main_phase(&mut e, p1);
    float_all_mana(&mut e, p1, 2);
    cast_with_floating(&mut e, p1, lightning_bolt());
    choose_targets(&mut e, p1, vec![], vec![p0]);
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    float_all_mana(&mut e, p0, 1);
    cast_with_floating(&mut e, p0, dawnfluke());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![p0]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, dawnfluke()).is_none());
    assert_eq!(e.state().players[0].life, 20);
}

//! `crates/cards/sets/2008/src/mor/offalsnout.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn offalsnout() -> CardIndex {
    card_index("f0a20c62-035d-408a-9385-8f2bc2a6d332")
}

#[test]
fn offalsnout_evoke_at_flash_speed_exiles_card_from_graveyard() {
    let (mut e, p0, p1) =
        cr_start(Duel::new(SEED, swamp()).hand(0, &[offalsnout(), llanowar_elves()]));
    let elf = hand_to_graveyard(&mut e, p0, llanowar_elves());
    reach_their_main_phase(&mut e, p1);
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, offalsnout());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![elf], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, offalsnout()).is_none());
    assert_eq!(e.state().object(elf).expect("exiled").zone, Zone::Exile);
}

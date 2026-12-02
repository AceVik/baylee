//! `crates/cards/sets/2008/src/mor/leaf_crowned_elder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leaf_crowned_elder() -> CardIndex {
    card_index("9416fd24-15a2-46d0-8b5f-55f5e7b65465")
}

fn everbark_shaman() -> CardIndex {
    card_index("cf319bc8-2aed-4c2c-8ae0-b669d2cf613e")
}

#[test]
fn leaf_crowned_elder_kinship_plays_matching_top_card_for_free() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[leaf_crowned_elder()])
            .hand(0, &[everbark_shaman()]),
    );
    let shaman = hand_to_library_top(&mut e, p0, everbark_shaman());

    reach_their_main_phase(&mut e, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![shaman]);
    choose_objects(&mut e, p0, vec![shaman]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(shaman).expect("cast free").zone,
        Zone::Battlefield
    );
}

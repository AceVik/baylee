//! `crates/cards/sets/2008/src/mor/everbark_shaman.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn everbark_shaman() -> CardIndex {
    card_index("cf319bc8-2aed-4c2c-8ae0-b669d2cf613e")
}

fn unstoppable_ash() -> CardIndex {
    card_index("4c0fa2f9-721e-45ac-ad74-68ad2523c658")
}

#[test]
fn everbark_shaman_exiles_treefolk_to_fetch_two_tapped_forests() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[everbark_shaman()])
            .hand(0, &[unstoppable_ash()]),
    );
    let shaman = on_battlefield(&e, p0, everbark_shaman()).expect("Shaman");
    let ash = hand_to_graveyard(&mut e, p0, unstoppable_ash());

    activate(&mut e, p0, everbark_shaman(), 0);
    choose_objects(&mut e, p0, vec![ash]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    choose_objects(&mut e, p0, options[..2].to_vec());
    pass_until(&mut e, stack_is_empty);

    assert!(is_tapped(&e, shaman));
    assert_eq!(
        e.state().object(ash).expect("exiled Treefolk").zone,
        Zone::Exile
    );
    let forests = all_on_battlefield(&e, p0, forest());
    assert_eq!(forests.len(), 2);
    assert!(forests.iter().all(|&f| is_tapped(&e, f)));
}

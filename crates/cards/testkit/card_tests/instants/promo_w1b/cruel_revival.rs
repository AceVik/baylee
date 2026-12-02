//! `cards/instants/promo_w1b/cruel_revival.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn cruel_revival() -> CardIndex {
    card_index("836d074a-8888-42a0-8dce-11ffce00d2f5")
}

#[test]
fn cruel_revival_destroys_non_zombie_through_regen_and_returns_own_zombie() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::RIVER_BOA, scathe_zombies()],
        &[cruel_revival(), scathe_zombies(), grizzly_bears()],
        &[scathe_zombies()],
    );
    let my_zombie = hand_to_graveyard(&mut engine, lk::P0, scathe_zombies());
    let my_bear_gy = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
    let their_zombie_gy = hand_to_graveyard(&mut engine, lk::P1, scathe_zombies());
    let boa = lk::obj(&engine, lk::P1, index::RIVER_BOA);
    let bf_zombie = lk::obj(&engine, lk::P1, scathe_zombies());

    // Float {G} for P1 so P1 can regenerate River Boa in response.
    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 1)]);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut engine, lk::P0, cruel_revival());

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected first target choice");
    };
    assert!(options.contains(&boa));
    assert!(!options.contains(&bf_zombie), "Zombie creature excluded");
    lk::aim(&mut engine, &[boa], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target choice");
    };
    assert!(options.contains(&my_zombie));
    assert!(!options.contains(&my_bear_gy), "non-Zombie in GY excluded");
    assert!(
        !options.contains(&their_zombie_gy),
        "opponent's GY Zombie excluded"
    );
    lk::aim(&mut engine, &[my_zombie], &[]);

    // Pass P0 priority so P1 activates River Boa's {G}: Regenerate before Cruel Revival resolves.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    let regen_ab = kit::offered(&engine, boa)[0];
    kit::activate_object(&mut engine, lk::P1, boa, regen_ab);
    lk::settle(&mut engine);

    assert!(
        in_graveyard(&engine, lk::P1, index::RIVER_BOA).is_some(),
        "It can't be regenerated"
    );
    assert!(in_hand(&engine, lk::P0, scathe_zombies()).is_some());
}

#[test]
fn cruel_revival_allows_zero_zombie_targets() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[cruel_revival()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut engine, lk::P0, cruel_revival());
    lk::aim(&mut engine, &[bears], &[]);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        lk::aim(&mut engine, &[], &[]);
    }
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
}

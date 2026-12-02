//! `crates/cards/sets/2002/src/tor/teroh_s_vanguard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn teroh_s_vanguard() -> CardIndex {
    card_index("32b0fc43-b5ce-4869-a780-946289305e5a")
}

/// Teroh's Vanguard ({3}{W} 2/3 Human Nomad, Flash):
/// "Threshold — As long as there are seven or more cards in your graveyard,
/// this creature has 'When this creature enters, creatures you control gain
/// protection from black until end of turn.'"
#[test]
fn teroh_s_vanguard_flashes_in_and_grants_pro_black_only_at_threshold() {
    // Below threshold: flashes in on opponent's turn, but grants no protection from black.
    let mut e_low = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES],
        &[teroh_s_vanguard()],
        &[],
    );
    seed_graveyard(&mut e_low, lk::P0, 6);
    let low_bears = lk::obj(&e_low, lk::P0, index::GRIZZLY_BEARS);
    let low_zombies = lk::obj(&e_low, lk::P1, index::SCATHE_ZOMBIES);

    reach_their_main_phase(&mut e_low, lk::P1);
    lk::pass_once(&mut e_low);
    lk::float(
        &mut e_low,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e_low, lk::P0, teroh_s_vanguard());
    lk::settle(&mut e_low);
    assert!(on_battlefield(&e_low, lk::P0, teroh_s_vanguard()).is_some());

    let _ = lk::attack(&mut e_low, &[low_zombies]);
    lk::block(&mut e_low, &[(low_bears, low_zombies)]);
    lk::through_combat(&mut e_low);
    assert!(
        in_graveyard(&e_low, lk::P0, index::GRIZZLY_BEARS).is_some(),
        "without threshold, black Scathe Zombies deals lethal damage to Grizzly Bears"
    );

    // At threshold (7+ cards in graveyard): flashing in gives your creatures protection from black.
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SCATHE_ZOMBIES],
        &[teroh_s_vanguard()],
        &[],
    );
    seed_graveyard(&mut e, lk::P0, 7);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, teroh_s_vanguard());
    lk::settle(&mut e);
    let vanguard = lk::obj(&e, lk::P0, teroh_s_vanguard());
    assert!(keywords(&e, vanguard).contains(KeywordSet::FLASH));

    let _ = lk::attack(&mut e, &[zombies]);
    lk::block(&mut e, &[(bears, zombies)]);
    lk::through_combat(&mut e);
    assert!(
        on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some(),
        "protection from black prevents combat damage from Scathe Zombies"
    );
    assert_eq!(lk::damage_on(&e, bears), 0);
    assert!(in_graveyard(&e, lk::P1, index::SCATHE_ZOMBIES).is_some());
}

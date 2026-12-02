//! `cards/creatures/promo_w3/desecration_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn desecration_elemental() -> CardIndex {
    card_index("38ff7aa1-e2cb-450d-a18f-45841f9f9337")
}

/// Desecration Elemental ({3}{B} 8/8 Fear Elemental):
/// "Fear"
/// "Whenever a player casts a spell, sacrifice a creature."
#[test]
fn desecration_elemental_has_fear_and_sacrifices_on_any_spell_cast() {
    let mut e = lk::game(
        SEED,
        &[desecration_elemental(), llanowar_elves()],
        &[grizzly_bears(), scathe_zombies(), ornithopter()],
        &[ornithopter()],
        &[ornithopter()],
    );
    let elem = lk::obj(&e, lk::P0, desecration_elemental());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_zombie = lk::obj(&e, lk::P1, scathe_zombies());
    let opp_thopter = lk::obj(&e, lk::P1, ornithopter());
    assert!(keywords(&e, elem).contains(KeywordSet::FEAR));

    // Fear: only black and/or artifact creatures can block.
    let offer = lk::attack(&mut e, &[elem]);
    assert!(!lk::may_block(&offer, opp_bear, elem));
    assert!(lk::may_block(&offer, opp_zombie, elem));
    assert!(lk::may_block(&offer, opp_thopter, elem));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 12);

    // P0 casts a spell -> must sacrifice a creature (chooses Llanowar Elves).
    cast_with_floating(&mut e, lk::P0, ornithopter());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![elf] })
        .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, elf), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, elem), Zone::Battlefield);

    // P1 casts a spell -> P0 must sacrifice another creature (chooses Elemental).
    reach_their_main_phase(&mut e, lk::P1);
    cast_with_floating(&mut e, lk::P1, ornithopter());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![elem],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, elem), Zone::Graveyard);
}

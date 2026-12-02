//! `cards/creatures/promo_w4/sakiko_mother_of_summer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sakiko_mother_of_summer() -> CardIndex {
    card_index("e4021e30-16bf-4178-9a3b-565bfdce4384")
}

/// Sakiko, Mother of Summer ({4}{G}{G} 3/3 Legendary Snake Shaman):
/// "Whenever a creature you control deals combat damage to a player, add that
/// much {G}. Until end of turn, you don't lose this mana as steps and phases
/// end."
#[test]
fn sakiko_adds_green_mana_on_combat_damage_that_persists_into_second_main() {
    let mut e = lk::game(
        SEED,
        &[sakiko_mother_of_summer(), grizzly_bears()],
        &[],
        &[grizzly_bears()],
        &[],
    );
    let sakiko = lk::obj(&e, lk::P0, sakiko_mother_of_summer());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(pt(&e, sakiko), (3, 3));

    // Attack unblocked with 3/3 Sakiko + 2/2 Bear -> 5 combat damage -> 5 {G} persists to Main 2.
    let _offer = lk::attack(&mut e, &[sakiko, bear]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 15);
    assert_eq!(
        lk::pool_of(&e, lk::P0, ManaColor::Green),
        5,
        "combat-damage green mana survives into second main phase"
    );

    // Spend 2 of the retained {G} to cast Grizzly Bears ({1}{G}), leaving 3 {G}.
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Green), 3);

    // Remaining mana empties at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}

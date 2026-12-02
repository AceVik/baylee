//! `cards/creatures/promo_w1a/zombie_mob.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn zombie_mob() -> CardIndex {
    card_index("c56f0f4c-c85a-4931-b22a-42dc5d1dc7dd")
}

/// Zombie Mob ({2}{B}{B} 2/0 Zombie):
/// "This creature enters with a +1/+1 counter on it for each creature card in
/// your graveyard.
/// When this creature enters, exile all creature cards from your graveyard."
#[test]
fn zombie_mob_enters_with_counters_for_your_graveyard_creatures_then_exiles_them() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears(), llanowar_elves(), forest()],
        &[gray_ogre()],
        &[zombie_mob()],
        &[],
    );
    let my_bears = lk::obj(&e, lk::P0, grizzly_bears());
    let my_elf = lk::obj(&e, lk::P0, llanowar_elves());
    let my_forest = lk::obj(&e, lk::P0, forest());
    let their_ogre = lk::obj(&e, lk::P1, gray_ogre());
    bury(&mut e, &[my_bears, my_elf, my_forest, their_ogre]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, zombie_mob());
    lk::settle(&mut e);

    let mob = lk::obj(&e, lk::P0, zombie_mob());
    assert_eq!(
        counters_on(&e, mob, CounterKind::P1P1),
        2,
        "counts only creature cards in your graveyard"
    );
    assert_eq!(pt(&e, mob), (4, 2));

    assert_eq!(lk::zone_of(&e, my_bears), Zone::Exile);
    assert_eq!(lk::zone_of(&e, my_elf), Zone::Exile);
    assert!(
        in_graveyard(&e, lk::P0, forest()).is_some(),
        "noncreature cards in your graveyard remain"
    );
    assert!(
        in_graveyard(&e, lk::P1, gray_ogre()).is_some(),
        "opponent's graveyard creature cards remain"
    );
}

#[test]
fn zombie_mob_dies_on_entry_with_no_creature_cards_in_graveyard() {
    let mut e = lk::game(SEED, &[], &[], &[zombie_mob()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, zombie_mob());
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, zombie_mob()).is_none());
    assert!(in_graveyard(&e, lk::P0, zombie_mob()).is_none());
    assert!(
        e.state()
            .zones
            .list(ZoneLocation::Exile(lk::P0))
            .iter()
            .any(
                |&id| e.state().object(id).and_then(|o| o.card).map(|c| c.index)
                    == Some(zombie_mob())
            ),
        "Zombie Mob dies as 2/0 to SBA, then its own ETB trigger exiles it from P0's graveyard"
    );
}

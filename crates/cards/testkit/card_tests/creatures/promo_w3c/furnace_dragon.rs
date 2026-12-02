//! Furnace Dragon — {6}{R}{R}{R} — Creature — Dragon (5/5)
//! "Affinity for artifacts; Flying; When this creature enters, if you cast it from
//! your hand, exile all artifacts."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn furnace_dragon() -> CardIndex {
    card_index("13d92af9-a6e2-4847-b2e9-179fe0cc840e")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

fn darksteel_ingot() -> CardIndex {
    card_index("a2529491-7389-4cfa-92d2-145eda779603")
}

fn zombify() -> CardIndex {
    card_index("bb95db4d-5017-4121-bf79-d68476602d8c")
}

#[test]
fn furnace_dragon_cast_from_hand_exiles_all_artifacts_including_indestructible() {
    let mut e = lk::game(
        11,
        &[sol_ring(), welding_jar(), grizzly_bears()],
        &[darksteel_ingot(), iron_myr(), scathe_zombies()],
        &[furnace_dragon()],
        &[],
    );
    let ingot = lk::obj(&e, lk::P1, darksteel_ingot());
    let myr = lk::obj(&e, lk::P1, iron_myr());
    let ring = lk::obj(&e, lk::P0, sol_ring());
    let jar = lk::obj(&e, lk::P0, welding_jar());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 3), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, furnace_dragon());
    lk::settle(&mut e);

    let dragon = lk::obj(&e, lk::P0, furnace_dragon());
    assert!(keywords(&e, dragon).contains(KeywordSet::FLYING));
    assert_eq!(lk::zone_of(&e, ring), Zone::Exile);
    assert_eq!(lk::zone_of(&e, jar), Zone::Exile);
    assert_eq!(lk::zone_of(&e, ingot), Zone::Exile);
    assert_eq!(lk::zone_of(&e, myr), Zone::Exile);
    assert!(on_battlefield(&e, lk::P0, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P1, scathe_zombies()).is_some());
}

#[test]
fn furnace_dragon_does_not_exile_artifacts_when_not_cast_from_hand() {
    let mut e = lk::game(
        12,
        &[sol_ring()],
        &[iron_myr()],
        &[furnace_dragon(), zombify()],
        &[],
    );
    let dragon_gy = hand_to_graveyard(&mut e, lk::P0, furnace_dragon());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    lk::cast_at(&mut e, lk::P0, zombify(), &[dragon_gy], &[]);

    assert!(on_battlefield(&e, lk::P0, furnace_dragon()).is_some());
    assert!(on_battlefield(&e, lk::P0, sol_ring()).is_some());
    assert!(on_battlefield(&e, lk::P1, iron_myr()).is_some());
}

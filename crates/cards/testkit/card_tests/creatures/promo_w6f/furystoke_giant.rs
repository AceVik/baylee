//! `cards/creatures/promo_w6f/furystoke_giant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn furystoke_giant() -> CardIndex {
    card_index("0cc62807-aeb4-4dfb-b001-4e40bf703497")
}

/// Furystoke Giant ({3}{R}{R} 3/3 Giant Warrior):
/// "When this creature enters, other creatures you control gain '{T}: This
/// creature deals 2 damage to any target' until end of turn."
/// "Persist"
#[test]
fn furystoke_giant_grants_other_creatures_tap_ping_and_persists_once() {
    let mut e = lk::game(SEED, &[grizzly_bears()], &[], &[furystoke_giant()], &[]);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Red, 2)],
    );
    cast_with_floating(&mut e, lk::P0, furystoke_giant());
    lk::settle(&mut e);

    let giant = lk::obj(&e, lk::P0, furystoke_giant());
    assert_eq!(pt(&e, giant), (3, 3));
    assert!(keywords(&e, giant).contains(KeywordSet::PERSIST));

    // Grizzly Bears gained the granted tap-for-2 ability; Furystoke Giant did not.
    let offer = priority_offer(&e);
    let bear_granted: Vec<u32> = offer
        .abilities
        .iter()
        .filter(|(src, idx)| *src == bear && baylee_engine::choice::granted_slot(*idx).is_some())
        .map(|(_, idx)| *idx)
        .collect();
    let giant_granted: Vec<u32> = offer
        .abilities
        .iter()
        .filter(|(src, idx)| *src == giant && baylee_engine::choice::granted_slot(*idx).is_some())
        .map(|(_, idx)| *idx)
        .collect();
    assert_eq!(bear_granted.len(), 1);
    assert!(
        giant_granted.is_empty(),
        "only OTHER creatures you control gain it"
    );

    // Tap Grizzly Bears to deal 2 damage to opponent.
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: bear,
            ability_index: bear_granted[0],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, bear));
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Persist returns Furystoke Giant once with a -1/-1 counter (2/2), then stays dead.
    kill(&mut e, giant);
    let back = lk::obj(&e, lk::P0, furystoke_giant());
    assert_eq!(counters_on(&e, back, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, back), (2, 2));

    kill(&mut e, back);
    assert!(on_battlefield(&e, lk::P0, furystoke_giant()).is_none());
    assert!(in_graveyard(&e, lk::P0, furystoke_giant()).is_some());
}

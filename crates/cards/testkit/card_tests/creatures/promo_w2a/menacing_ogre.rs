//! `cards/creatures/promo_w2a/menacing_ogre.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn menacing_ogre() -> CardIndex {
    card_index("8efcd591-c576-4d25-9670-578c5e3263a1")
}

fn cast_ogre_with_choices(p0_choice: u32, p1_choice: u32) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game(SEED, &[], &[], &[menacing_ogre()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, lk::P0, menacing_ogre());
    for _ in 0..2 {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        let Pending::ChooseNumber { player, .. } = e.pending().clone() else {
            unreachable!()
        };
        let n = if player == lk::P0 {
            p0_choice
        } else {
            p1_choice
        };
        e.apply(player, PlayerAction::ChooseNumber(n)).unwrap();
    }
    lk::settle(&mut e);
    let ogre = lk::obj(&e, lk::P0, menacing_ogre());
    (e, ogre)
}

/// Menacing Ogre ({3}{R}{R} 3/3 Trample, Haste Ogre):
/// "When this creature enters, each player secretly chooses a number. Then
/// those numbers are revealed. Each player with the highest number loses that
/// much life. If you are one of those players, put two +1/+1 counters on this
/// creature."
#[test]
fn menacing_ogre_controller_highest_loses_life_gets_counters_and_has_haste() {
    let (mut e, ogre) = cast_ogre_with_choices(4, 2);

    assert_eq!(lk::life(&e, lk::P0), 16, "highest bidder P0 lost 4 life");
    assert_eq!(lk::life(&e, lk::P1), 20);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, ogre), (5, 5));
    assert!(keywords(&e, ogre).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, ogre).contains(KeywordSet::HASTE));
    assert!(
        lk::attackers_offered(&mut e).contains(&ogre),
        "haste allows immediate attack"
    );
}

#[test]
fn menacing_ogre_opponent_highest_loses_life_and_no_counters_added() {
    let (e, ogre) = cast_ogre_with_choices(1, 5);

    assert_eq!(lk::life(&e, lk::P0), 20);
    assert_eq!(lk::life(&e, lk::P1), 15, "highest bidder P1 lost 5 life");
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, ogre), (3, 3));
}

#[test]
fn menacing_ogre_tie_makes_both_players_lose_life_and_adds_counters() {
    let (e, ogre) = cast_ogre_with_choices(3, 3);

    assert_eq!(lk::life(&e, lk::P0), 17);
    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(
        counters_on(&e, ogre, CounterKind::P1P1),
        2,
        "tied controller is one of the highest players"
    );
    assert_eq!(pt(&e, ogre), (5, 5));
}

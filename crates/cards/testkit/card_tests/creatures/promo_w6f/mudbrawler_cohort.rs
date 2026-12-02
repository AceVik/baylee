//! `cards/creatures/promo_w6f/mudbrawler_cohort.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mudbrawler_cohort() -> CardIndex {
    card_index("788bd9ae-b78e-4c86-bf12-d4e19780491a")
}

/// Mudbrawler Cohort ({1}{R} 1/1 Goblin Warrior):
/// "Haste"
/// "This creature gets +1/+1 as long as you control another red creature."
#[test]
fn mudbrawler_cohort_has_haste_and_grows_only_with_another_red_creature_you_control() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[gray_ogre()],
        &[mudbrawler_cohort(), gray_ogre()],
        &[],
    );

    // Cast Mudbrawler Cohort: alone on your red side -> 1/1 with haste.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut e, lk::P0, mudbrawler_cohort());
    lk::settle(&mut e);
    let cohort = lk::obj(&e, lk::P0, mudbrawler_cohort());
    assert!(keywords(&e, cohort).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, cohort), (1, 1));

    // Cast another red creature (Gray Ogre): Mudbrawler Cohort becomes 2/2.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut e, lk::P0, gray_ogre());
    lk::settle(&mut e);
    let my_ogre = lk::obj(&e, lk::P0, gray_ogre());
    assert_eq!(pt(&e, cohort), (2, 2));

    // Haste lets Mudbrawler Cohort attack on the turn it entered.
    let attackers = lk::attackers_offered(&mut e);
    assert!(attackers.contains(&cohort));
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(cohort, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Losing the other red creature shrinks it back to 1/1.
    kill(&mut e, my_ogre);
    assert_eq!(pt(&e, cohort), (1, 1));
}

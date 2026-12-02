//! `cards/creatures/promo_w1a/phantasmal_sphere.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn phantasmal_sphere() -> CardIndex {
    card_index("4230c7a3-4591-411e-afab-d2bfb58446de")
}

/// Phantasmal Sphere ({1}{U} 0/1 Illusion, Flying):
/// "At the beginning of your upkeep, put a +1/+1 counter on this creature, then
/// sacrifice this creature unless you pay {1} for each +1/+1 counter on it.
/// When this creature leaves the battlefield, target opponent creates an X/X
/// blue Orb creature token with flying, where X is the number of +1/+1 counters
/// on this creature."
#[test]
fn phantasmal_sphere_grows_taxes_and_leaves_an_x_x_flying_orb_for_opponent() {
    let mut e = lk::game(
        SEED,
        &[island(), island()],
        &[],
        &[phantasmal_sphere()],
        &[],
    );

    cast_from_hand(&mut e, lk::P0, phantasmal_sphere());
    lk::settle(&mut e);
    let sphere = lk::obj(&e, lk::P0, phantasmal_sphere());
    assert_eq!(pt(&e, sphere), (0, 1));
    assert!(keywords(&e, sphere).contains(KeywordSet::FLYING));

    // Turn 3 upkeep: upkeep trigger is on the stack; tap one Island to pay {1}.
    reach_their_main_phase(&mut e, lk::P1);
    lk::to_step(&mut e, lk::P0, Step::Upkeep);
    let land = lands_of(&e, lk::P0)[0];
    e.apply(lk::P0, PlayerAction::ActivateManaAbility { source: land })
        .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert!(
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana: 1 },
                ..
            } if *player == lk::P0
        ),
        "first upkeep adds a counter then asks for {{1}}, got {:?}",
        e.pending()
    );
    assert_eq!(counters_on(&e, sphere, CounterKind::P1P1), 1);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(pt(&e, sphere), (1, 2));

    // Turn 5 upkeep: second counter goes on, tax is {2}; decline -> sacrificed.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert!(
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayTax { mana: 2 },
                ..
            } if *player == lk::P0
        ),
        "second upkeep adds a second counter then asks for {{2}}, got {:?}",
        e.pending()
    );
    assert_eq!(counters_on(&e, sphere, CounterKind::P1P1), 2);
    lk::yes_no(&mut e, false);

    // Leaves-the-battlefield trigger targets an opponent.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(player_options, vec![lk::P1]);
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, phantasmal_sphere()).is_some());
    let orbs = tokens_of(&e, lk::P1);
    assert_eq!(orbs.len(), 1, "target opponent created one Orb token");
    assert_eq!(
        pt(&e, orbs[0]),
        (2, 2),
        "X is the last-known count of +1/+1 counters on Phantasmal Sphere"
    );
    assert!(keywords(&e, orbs[0]).contains(KeywordSet::FLYING));
    assert!(
        e.state()
            .object(orbs[0])
            .unwrap()
            .characteristics()
            .colors
            .contains(baylee_core::color::Color::Blue)
    );
}

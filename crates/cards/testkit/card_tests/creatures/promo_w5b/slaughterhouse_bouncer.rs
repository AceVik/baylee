//! `crates/cards/sets/2006/src/dis/slaughterhouse_bouncer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn slaughterhouse_bouncer() -> CardIndex {
    card_index("82076865-7917-4d3b-8fe8-c21bfcd64d29")
}

/// Slaughterhouse Bouncer ({4}{B} 3/3 Ogre Warrior):
/// "Hellbent — When this creature dies, if you have no cards in hand, target
/// creature gets -3/-3 until end of turn."
#[test]
fn slaughterhouse_bouncer_shrinks_creature_on_death_only_when_hellbent() {
    // Hellbent active (hand becomes empty when casting Bolt) -> kills 3/3 Hill Giant.
    let mut e = lk::game(
        SEED,
        &[slaughterhouse_bouncer()],
        &[index::HILL_GIANT],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let bouncer = lk::obj(&e, lk::P0, slaughterhouse_bouncer());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(&mut e, lk::P0, index::LIGHTNING_BOLT, 0, 0, &[bouncer], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);

    // Control: 1 card left in hand -> Hellbent does NOT trigger, Hill Giant survives as 3/3.
    let mut e_hand = lk::game(
        SEED + 1,
        &[slaughterhouse_bouncer()],
        &[index::HILL_GIANT],
        &[index::LIGHTNING_BOLT, swamp()],
        &[],
    );
    let bouncer2 = lk::obj(&e_hand, lk::P0, slaughterhouse_bouncer());
    let giant2 = lk::obj(&e_hand, lk::P1, index::HILL_GIANT);

    lk::float(&mut e_hand, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e_hand, lk::P0, index::LIGHTNING_BOLT, &[bouncer2], &[]);
    assert_eq!(lk::zone_of(&e_hand, giant2), Zone::Battlefield);
    assert_eq!(pt(&e_hand, giant2), (3, 3));
}

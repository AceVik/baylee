//! `sets/2013/src/dgm/showstopper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn showstopper() -> CardIndex {
    card_index("0441a901-31ce-419f-a898-e9a9ad4ab351")
}

/// Showstopper (`0441a901-31ce-419f-a898-e9a9ad4ab351`) — {1}{B}{R} Instant:
/// `Until end of turn, creatures you control gain "When this creature dies, it deals 2 damage to
/// target creature an opponent controls."`
#[test]
fn showstopper_grants_dies_trigger_that_deals_two_damage_to_opposing_creature() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS],
        &[showstopper(), index::SHOCK],
        &[],
    );
    let p0_bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let p1_bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);

    lk::float(&mut e, P0, &[(ManaColor::Black, 2), (ManaColor::Red, 2)]);
    lk::cast_at(&mut e, P0, showstopper(), &[], &[]);

    // Kill P0's Bears with Shock; its granted dies trigger asks for an opponent's creature.
    lk::announce(&mut e, P0, index::SHOCK, 0, 0, &[p0_bears], &[]);
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    let Pending::ChooseTargets {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!(
            "expected granted dies-trigger target choice, got {:?}",
            e.pending()
        );
    };
    assert_eq!((player, options), (P0, vec![p1_bears]));
    lk::aim(&mut e, &[p1_bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, p0_bears), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, p1_bears),
        Zone::Graveyard,
        "dies trigger kills Bears"
    );
}

//! `sets/2013/src/gtc/gruul_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn gruul_charm() -> CardIndex {
    card_index("e552cab2-cee0-4420-9419-4bada4b2f241")
}

/// Gruul Charm (`e552cab2-cee0-4420-9419-4bada4b2f241`) — {R}{G} Instant:
/// Choose one — Creatures without flying can't block this turn; or gain control of all
/// permanents you own; or Gruul Charm deals 3 damage to each creature with flying.
#[test]
fn gruul_charm_mode_0_stops_nonflyers_blocking_and_mode_2_burns_flyers() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[
            index::GRIZZLY_BEARS,
            index::ZEPHYR_SPRITE,
            index::SERRA_ANGEL,
        ],
        &[gruul_charm(), gruul_charm()],
        &[],
    );
    let attacker = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let ground_blocker = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let sprite = lk::obj(&e, P1, index::ZEPHYR_SPRITE);
    let angel = lk::obj(&e, P1, index::SERRA_ANGEL);

    // Mode 0: creatures without flying can't block this turn.
    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Green, 1)]);
    lk::cast_modal(&mut e, P0, gruul_charm(), 0, 0, &[], &[]);
    let offer = lk::attack(&mut e, &[attacker]);
    assert!(!lk::may_block(&offer, ground_blocker, attacker));
    assert!(lk::may_block(&offer, sprite, attacker));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Mode 2: 3 damage to each creature with flying only.
    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Green, 1)]);
    lk::cast_modal(&mut e, P0, gruul_charm(), 2, 0, &[], &[]);
    assert_eq!(lk::zone_of(&e, sprite), Zone::Graveyard, "1/1 flyer killed");
    assert_eq!(lk::damage_on(&e, angel), 3, "4/4 flyer takes 3");
    assert_eq!(
        lk::damage_on(&e, ground_blocker),
        0,
        "ground creature untouched"
    );
}

#[test]
fn gruul_charm_mode_1_reclaims_stolen_permanent_you_own() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[gruul_charm()],
        &[index::CONTROL_MAGIC],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);

    // P1 steals P0's Bears with Control Magic.
    reach_their_main_phase(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Blue, 4)]);
    lk::cast_at(&mut e, P1, index::CONTROL_MAGIC, &[bears], &[]);
    assert_eq!(e.state().object(bears).unwrap().controller, P1);

    // P0 casts Gruul Charm mode 1 to regain control of all permanents P0 owns.
    lk::pass_once(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Green, 1)]);
    lk::cast_modal(&mut e, P0, gruul_charm(), 1, 0, &[], &[]);
    assert_eq!(e.state().object(bears).unwrap().controller, P0);
}

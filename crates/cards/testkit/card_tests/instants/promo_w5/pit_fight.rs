//! `sets/2013/src/gtc/pit_fight.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn pit_fight() -> CardIndex {
    card_index("ef4b0ced-70a1-41d8-9aed-34e75f979c5f")
}

/// Pit Fight (`ef4b0ced-70a1-41d8-9aed-34e75f979c5f`) — {1}{R/G} Instant:
/// "Target creature you control fights another target creature."
#[test]
fn pit_fight_excludes_self_as_second_target_and_resolves_fight() {
    let mut e = lk::game(
        SEED,
        &[index::HILL_GIANT, index::LLANOWAR_ELVES],
        &[index::GRIZZLY_BEARS],
        &[pit_fight()],
        &[],
    );
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);

    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, pit_fight());
    lk::aim(&mut e, &[giant], &[]);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected second target choice");
    };
    assert!(!options.contains(&giant), "a creature cannot fight itself");
    assert!(options.contains(&bears) && options.contains(&elves));
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(
        lk::zone_of(&e, bears),
        Zone::Graveyard,
        "2/2 dies to 3 damage"
    );
    assert_eq!(lk::zone_of(&e, giant), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, giant), 2, "3/3 takes 2 damage from Bears");
}

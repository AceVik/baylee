//! Retro-Mutation, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

/// "It can't attack and loses all abilities": the first half is a rule about
/// the creature and stays when its abilities go (CR 613.11). Records from
/// before rules revision 6 keep the attack they allowed.
#[test]
fn retro_mutation_keeps_the_turtle_at_home_without_abilities() {
    let retro_mutation = card_index("d8b5de6d-8654-4550-bccb-79de6cbef4d5");
    for (revision, attacks) in [(5, true), (baylee_core::preset::RULES_REVISION, false)] {
        let p0 = PlayerId::new(0);
        let mut e = lk::game_at(
            revision,
            SEED,
            &[grizzly_bears(), llanowar_elves()],
            &[],
            &[retro_mutation],
            &[],
        );
        let bear = lk::obj(&e, p0, grizzly_bears());
        let elves = lk::obj(&e, p0, llanowar_elves());
        lk::float(&mut e, p0, &[(ManaColor::Blue, 3)]);
        lk::cast_at(&mut e, p0, retro_mutation, &[elves], &[]);
        assert_eq!(pt(&e, elves), (0, 1));
        assert!(!lk::offered(&e, llanowar_elves(), p0, 0), "no mana ability");
        let offered = lk::attackers_offered(&mut e);
        assert!(offered.contains(&bear), "revision {revision}");
        assert_eq!(offered.contains(&elves), attacks, "revision {revision}");
    }
}

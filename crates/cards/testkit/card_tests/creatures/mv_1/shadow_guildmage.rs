//! `cards/creatures/mv_1/shadow_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn shadow_guildmage() -> CardIndex {
    card_index("cdda63d7-e3ea-455c-b7d4-c6cfdda2703c")
}

/// "{U}, {T}: Put target creature you control on top of its owner's library."
/// Player 0's Ogre is a target, player 1's Giant is not, and nobody is asked
/// about the bottom. Below revision 6 the ability was missing.
#[test]
fn shadow_guildmage_puts_your_creature_on_top_of_its_library() {
    let mut e = lk::game_now(
        SEED,
        &[shadow_guildmage(), gray_ogre()],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let mage = lk::obj(&e, lk::P0, shadow_guildmage());
    let ogre = lk::obj(&e, lk::P0, gray_ogre());
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, lk::P0, shadow_guildmage(), 0);
    let mut options = aim_at(&mut e, lk::P0, ogre);
    options.sort_unstable();
    let mut mine = vec![mage, ogre];
    mine.sort_unstable();
    assert_eq!(options, mine, "creatures you control");
    lk::settle(&mut e);
    let library = e.state().zones.list(ZoneLocation::Library(lk::P0));
    assert_eq!(library.last(), Some(&ogre));
    assert!(lk::tapped(&e, mage));

    let mut old = lk::game_at(5, SEED, &[shadow_guildmage()], &[], &[], &[]);
    lk::float(&mut old, lk::P0, &[(ManaColor::Blue, 1)]);
    let mage = lk::obj(&old, lk::P0, shadow_guildmage());
    let Pending::Priority { legal, .. } = old.pending() else {
        panic!("priority expected")
    };
    assert!(legal.abilities.iter().all(|(id, _)| *id != mage));
}

/// "{R}, {T}: This creature deals 1 damage to any target and 1 damage to you."
/// It is the second ability now and was the only one below revision 6.
#[test]
fn shadow_guildmage_pings_any_target_and_its_controller() {
    for (revision, ability) in [(RULES_REVISION, 1), (5, 0)] {
        for at_player in [true, false] {
            let mut e = lk::game_at(
                revision,
                SEED,
                &[shadow_guildmage()],
                &[index::HILL_GIANT],
                &[],
                &[],
            );
            let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
            lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
            let (objects, players): (&[ObjectId], &[PlayerId]) = if at_player {
                (&[], &[lk::P1])
            } else {
                (&[giant], &[])
            };
            lk::use_ability(
                &mut e,
                lk::P0,
                shadow_guildmage(),
                ability,
                objects,
                players,
            );
            assert_eq!(lk::life(&e, lk::P0), 19);
            assert_eq!(lk::life(&e, lk::P1), 20 - i32::from(at_player));
            assert_eq!(lk::damage_on(&e, giant), u16::from(!at_player));
            assert!(
                !lk::offered(&e, shadow_guildmage(), lk::P0, ability),
                "tapped"
            );
        }
    }
}

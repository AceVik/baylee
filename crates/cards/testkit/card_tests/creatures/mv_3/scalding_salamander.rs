//! `cards/creatures/mv_3/scalding_salamander.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn scalding_salamander() -> CardIndex {
    card_index("fcca3c9d-a2b6-4f29-b43c-2f061074a332")
}

/// "Whenever this creature attacks, you may have it deal 1 damage to each
/// creature without flying defending player controls." Player 1's two
/// creatures on the ground are hurt, their flier, player 0's own Ogre and the
/// player are not; declined, nobody is. Below revision 6 nothing was asked.
#[test]
fn scalding_salamander_scalds_the_defenders_creatures_on_the_ground() {
    for answer in [Some(true), Some(false), None] {
        let revision = if answer.is_some() { RULES_REVISION } else { 5 };
        let mut e = lk::game_at(
            revision,
            SEED,
            &[scalding_salamander(), gray_ogre()],
            &[
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
                index::AIR_ELEMENTAL,
            ],
            &[],
            &[],
        );
        let salamander = lk::obj(&e, lk::P0, scalding_salamander());
        let ogre = lk::obj(&e, lk::P0, gray_ogre());
        let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
        let lions = lk::obj(&e, lk::P1, index::SAVANNAH_LIONS);
        let air = lk::obj(&e, lk::P1, index::AIR_ELEMENTAL);
        lk::attackers_offered(&mut e);
        e.apply(
            lk::P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(salamander, Defender::Player(lk::P1))],
            },
        )
        .unwrap();
        if let Some(yes) = answer {
            assert_eq!(lk::until_asked(&mut e), lk::P0, "you may");
            lk::yes_no(&mut e, yes);
        }
        pass_until(&mut e, stack_is_empty);
        let scalded = answer == Some(true);
        assert_eq!(lk::damage_on(&e, giant), u16::from(scalded));
        assert_eq!(lk::zone_of(&e, lions) == Zone::Graveyard, scalded);
        for spared in [salamander, ogre, air] {
            assert_eq!(lk::damage_on(&e, spared), 0);
        }
        assert_eq!(lk::life(&e, lk::P1), 20);
    }
}

//! Falling Timber (PLS #79), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Kicker—Sacrifice a land. Prevent all combat damage target creature would
/// deal this turn. If this spell was kicked, prevent all combat damage another
/// target creature would deal this turn."
#[test]
fn falling_timber_stops_the_damage_of_one_creature_or_two() {
    for kicked in [false, true] {
        let mut e = lk::game_now(
            SEED,
            &[index::GRIZZLY_BEARS, gray_ogre(), forest()],
            &[],
            &[index::FALLING_TIMBER],
            &[],
        );
        let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&e, lk::P0, gray_ogre());
        let land = lk::obj(&e, lk::P0, forest());
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
        cast_with_floating(&mut e, lk::P0, index::FALLING_TIMBER);
        for _ in 0..6 {
            match e.pending().clone() {
                Pending::ChooseCastMode { .. } => {
                    let kind = if kicked {
                        CastModeKind::Kicked
                    } else {
                        CastModeKind::Normal
                    };
                    let mode = choose_cast_kind(&e, kind);
                    e.apply(lk::P0, PlayerAction::ChooseMode(mode)).unwrap();
                }
                Pending::YesNo { .. } => lk::yes_no(&mut e, kicked),
                Pending::ChooseCards { .. } => lk::choose(&mut e, &[land]),
                Pending::ChooseTargets { max, .. } => {
                    assert_eq!(max, if kicked { 2 } else { 1 });
                    let both = [bears, ogre];
                    lk::aim(&mut e, &both[..usize::try_from(max).unwrap()], &[]);
                }
                _ => break,
            }
        }
        lk::settle(&mut e);
        let home = if kicked {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(lk::zone_of(&e, land), home);
        lk::attack(&mut e, &[bears, ogre]);
        lk::through_combat(&mut e);
        let dealt = if kicked { 0 } else { 2 };
        assert_eq!(lk::life(&e, lk::P1), 20 - dealt, "kicked: {kicked}");
    }
}

//! `cards/creatures/promo_w1a/deathcoil_wurm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn deathcoil_wurm() -> CardIndex {
    card_index("48408f60-56bc-402f-ba19-c9dc53836765")
}

/// Deathcoil Wurm ({6}{G}{G} 7/6 Wurm):
/// "You may have this creature assign its combat damage as though it weren't
/// blocked."
#[test]
fn deathcoil_wurm_may_assign_combat_damage_to_defending_player_or_blocker() {
    for as_unblocked in [true, false] {
        let mut e = lk::game(SEED, &[deathcoil_wurm()], &[index::WALL_OF_STONE], &[], &[]);
        let wurm = lk::obj(&e, lk::P0, deathcoil_wurm());
        let wall = lk::obj(&e, lk::P1, index::WALL_OF_STONE);

        let _ = lk::attack(&mut e, &[wurm]);
        lk::block(&mut e, &[(wall, wurm)]);
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::YesNo {
                    prompt: YesNoPrompt::AssignDamageAsThoughUnblocked { .. },
                    ..
                }
            )
        });
        lk::yes_no(&mut e, as_unblocked);
        lk::through_combat(&mut e);

        if as_unblocked {
            assert_eq!(lk::life(&e, lk::P1), 13);
            assert_eq!(lk::damage_on(&e, wall), 0);
        } else {
            assert_eq!(lk::life(&e, lk::P1), 20);
            assert_eq!(lk::damage_on(&e, wall), 7);
        }
    }
}

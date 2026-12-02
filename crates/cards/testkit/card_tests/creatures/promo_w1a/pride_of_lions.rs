//! `cards/creatures/promo_w1a/pride_of_lions.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn pride_of_lions() -> CardIndex {
    card_index("5b5e0df8-f8f0-40a1-9814-89d73a026ad0")
}

/// Pride of Lions ({3}{G}{G} 4/4 Cat):
/// "You may have this creature assign its combat damage as though it weren't
/// blocked."
#[test]
fn pride_of_lions_may_assign_combat_damage_as_though_unblocked_or_to_blocker() {
    for as_unblocked in [true, false] {
        let mut e = lk::game(SEED, &[pride_of_lions()], &[index::WALL_OF_STONE], &[], &[]);
        let lions = lk::obj(&e, lk::P0, pride_of_lions());
        let wall = lk::obj(&e, lk::P1, index::WALL_OF_STONE);

        let _ = lk::attack(&mut e, &[lions]);
        lk::block(&mut e, &[(wall, lions)]);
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
            assert_eq!(lk::life(&e, lk::P1), 16);
            assert_eq!(lk::damage_on(&e, wall), 0);
        } else {
            assert_eq!(lk::life(&e, lk::P1), 20);
            assert_eq!(lk::damage_on(&e, wall), 4);
        }
    }
}

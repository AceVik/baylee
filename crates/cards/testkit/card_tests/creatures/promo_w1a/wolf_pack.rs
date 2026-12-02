//! `cards/creatures/promo_w1a/wolf_pack.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn wolf_pack() -> CardIndex {
    card_index("ec58a82f-8c78-4f88-90d5-e32d83be7a48")
}

/// Wolf Pack ({6}{G}{G} 7/6 Wolf):
/// "You may have this creature assign its combat damage as though it weren't
/// blocked."
#[test]
fn wolf_pack_may_assign_combat_damage_as_though_unblocked_or_to_blocker() {
    for as_unblocked in [true, false] {
        let mut e = lk::game(SEED, &[wolf_pack()], &[index::WALL_OF_STONE], &[], &[]);
        let pack = lk::obj(&e, lk::P0, wolf_pack());
        let wall = lk::obj(&e, lk::P1, index::WALL_OF_STONE);

        let _ = lk::attack(&mut e, &[pack]);
        lk::block(&mut e, &[(wall, pack)]);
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

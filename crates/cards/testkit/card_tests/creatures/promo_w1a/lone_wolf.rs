//! `cards/creatures/promo_w1a/lone_wolf.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn lone_wolf() -> CardIndex {
    card_index("f77dfcb6-72b0-4d50-8177-6f6c57a034b9")
}

/// Lone Wolf ({2}{G} 2/2 Wolf):
/// "You may have this creature assign its combat damage as though it weren't
/// blocked."
#[test]
fn lone_wolf_may_assign_combat_damage_as_though_unblocked_or_to_blocker() {
    for as_unblocked in [true, false] {
        let mut e = lk::game(SEED, &[lone_wolf()], &[giant_spider()], &[], &[]);
        let wolf = lk::obj(&e, lk::P0, lone_wolf());
        let spider = lk::obj(&e, lk::P1, giant_spider());

        let _ = lk::attack(&mut e, &[wolf]);
        lk::block(&mut e, &[(spider, wolf)]);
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

        assert!(in_graveyard(&e, lk::P0, lone_wolf()).is_some());
        if as_unblocked {
            assert_eq!(lk::life(&e, lk::P1), 18);
            assert_eq!(lk::damage_on(&e, spider), 0);
        } else {
            assert_eq!(lk::life(&e, lk::P1), 20);
            assert_eq!(lk::damage_on(&e, spider), 2);
        }
    }
}

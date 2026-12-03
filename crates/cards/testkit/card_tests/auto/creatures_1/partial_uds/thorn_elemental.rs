use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

#[test]
fn thorn_elemental_can_assign_its_damage_as_though_unblocked() {
    let elemental_card = card_index("9cdf840d-314e-46ef-9c04-74f145d9e65b");
    let (attacker, defender) = (lk::P0, lk::P1);

    for assign_as_unblocked in [true, false] {
        let mut engine = lk::game(SEED, &[elemental_card], &[grizzly_bears()], &[], &[]);
        let elemental = lk::obj(&engine, attacker, elemental_card);
        let bears = lk::obj(&engine, defender, grizzly_bears());
        lk::attack(&mut engine, &[elemental]);
        lk::block(&mut engine, &[(bears, elemental)]);
        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::AssignDamageAsThoughUnblocked { attacker: object },
                    ..
                } if *player == attacker && *object == elemental
            )
        });
        lk::yes_no(&mut engine, assign_as_unblocked);
        lk::to_step(&mut engine, attacker, Step::CombatEnd);

        assert_eq!(lk::damage_on(&engine, elemental), 2);
        if assign_as_unblocked {
            assert_eq!(lk::life(&engine, defender), 13);
            assert_eq!(
                on_battlefield(&engine, defender, grizzly_bears()),
                Some(bears)
            );
            assert_eq!(lk::damage_on(&engine, bears), 0);
        } else {
            assert_eq!(lk::life(&engine, defender), 20);
            assert!(in_graveyard(&engine, defender, grizzly_bears()).is_some());
        }
    }
}

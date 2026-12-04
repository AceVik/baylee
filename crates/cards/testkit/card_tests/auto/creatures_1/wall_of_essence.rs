use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index::{BRAVE_THE_SANDS, GRIZZLY_BEARS, HILL_GIANT, RAKALITE};
use baylee_engine::turn::{Phase, Step};

#[test]
fn wall_of_essence_gains_life_for_actual_combat_damage_from_both_attackers_even_if_it_dies() {
    let essence = card_index("1374ac18-01bd-452f-af72-a5f96285ed69");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[HILL_GIANT, GRIZZLY_BEARS],
        &[essence, BRAVE_THE_SANDS, RAKALITE],
        &[],
        &[],
    );
    let giant = lk::obj(&engine, p0, HILL_GIANT);
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let wall = lk::obj(&engine, p1, essence);
    lk::attack(&mut engine, &[giant, bear]);
    lk::block(&mut engine, &[(wall, giant), (wall, bear)]);
    lk::to_step(&mut engine, p1, Step::DeclareBlockers);
    lk::float(&mut engine, p1, &[(ManaColor::Colorless, 2)]);
    lk::use_ability(&mut engine, p1, RAKALITE, 0, &[wall], &[]);

    kit::drive(
        &mut engine,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| {
            let Pending::AllocatePrevention {
                player,
                choice,
                damage,
                total: 1,
                ..
            } = pending
            else {
                return None;
            };
            assert_eq!(*player, p1);
            assert_eq!(damage.len(), 2);
            let part = damage.iter().find(|part| part.source == giant).unwrap();
            Some(PlayerAction::AllocatePrevention {
                choice: *choice,
                allocation: vec![(part.id, 1)],
            })
        },
    );
    assert_eq!(in_graveyard(&engine, p1, essence), Some(wall));
    assert_eq!(lk::life(&engine, p1), 24);
    assert_eq!(lk::life(&engine, p0), 20);
}

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, SHOCK, UNSUMMON, WALL_OF_STONE};
use baylee_engine::turn::{Phase, Step};

#[test]
fn warrior_en_kor_redirects_combat_damage_once_for_each_activated_shield() {
    let warrior = card_index("1245b165-e26f-4839-8468-2e95148fc6f6");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[GRIZZLY_BEARS],
        &[warrior, HILL_GIANT, WALL_OF_STONE],
        &[SHOCK],
        &[],
    );
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let source = lk::obj(&engine, p1, warrior);
    let giant = lk::obj(&engine, p1, HILL_GIANT);
    let wall = lk::obj(&engine, p1, WALL_OF_STONE);
    lk::attack(&mut engine, &[bear]);
    lk::block(&mut engine, &[(source, bear)]);
    lk::to_step(&mut engine, p1, Step::DeclareBlockers);
    lk::use_ability(&mut engine, p1, warrior, 0, &[giant], &[]);
    lk::to_step(&mut engine, p1, Step::DeclareBlockers);
    lk::use_ability(&mut engine, p1, warrior, 0, &[wall], &[]);

    kit::drive(
        &mut engine,
        |e| e.state().turn.phase == Phase::SecondMain,
        |_, pending| {
            let Pending::ChooseDamageEffect {
                player,
                choice,
                options,
                ..
            } = pending
            else {
                return None;
            };
            assert_eq!(*player, p1);
            Some(PlayerAction::ChooseDamageEffect {
                choice: *choice,
                effect: options[0].id,
            })
        },
    );
    assert_eq!(lk::damage_on(&engine, source), 0);
    assert_eq!(lk::damage_on(&engine, giant), 1);
    assert_eq!(lk::damage_on(&engine, wall), 1);

    lk::float(&mut engine, p0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, p0, SHOCK, &[source], &[]);
    assert_eq!(in_graveyard(&engine, p1, warrior), Some(source));
    assert_eq!(lk::damage_on(&engine, giant), 1);
    assert_eq!(lk::damage_on(&engine, wall), 1);
}

#[test]
fn warrior_en_kor_redirects_noncombat_damage_only_to_a_live_target_this_turn() {
    let warrior = card_index("1245b165-e26f-4839-8468-2e95148fc6f6");
    let (p0, p1) = (lk::P0, lk::P1);
    for (bounce, next_turn) in [(false, false), (true, false), (false, true)] {
        let mut engine = lk::game(SEED, &[warrior, HILL_GIANT], &[], &[SHOCK, UNSUMMON], &[]);
        let source = lk::obj(&engine, p0, warrior);
        let giant = lk::obj(&engine, p0, HILL_GIANT);
        lk::use_ability(&mut engine, p0, warrior, 0, &[giant], &[]);
        if bounce {
            lk::float(&mut engine, p0, &[(ManaColor::Blue, 1)]);
            lk::cast_at(&mut engine, p0, UNSUMMON, &[giant], &[]);
        }
        if next_turn {
            reach_their_main_phase(&mut engine, p1);
            pass_until(&mut engine, |e| at_rest(e, p0));
        }

        lk::float(&mut engine, p0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut engine, p0, SHOCK, &[source], &[]);
        let redirect = !bounce && !next_turn;
        assert_eq!(
            on_battlefield(&engine, p0, warrior),
            redirect.then_some(source)
        );
        assert_eq!(lk::damage_on(&engine, giant), u16::from(redirect));
    }
}

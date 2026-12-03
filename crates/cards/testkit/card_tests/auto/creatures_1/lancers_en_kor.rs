use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index::{
    GRIZZLY_BEARS, LIGHTNING_BOLT, PLANAR_INCISION, WALL_OF_STONE,
};

#[test]
fn lancers_en_kor_redirect_only_one_point_per_activation_to_your_creatures() {
    let lancers = card_index("ef49dc78-9fd9-4cf8-af10-5a6b8ef7fc57");
    let (p0, p1) = (lk::P0, lk::P1);
    for two_shields in [false, true] {
        let mut engine = lk::game(
            SEED,
            &[lancers, GRIZZLY_BEARS, WALL_OF_STONE],
            &[GRIZZLY_BEARS],
            &[LIGHTNING_BOLT],
            &[],
        );
        let source = lk::obj(&engine, p0, lancers);
        let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
        let wall = lk::obj(&engine, p0, WALL_OF_STONE);
        let theirs = lk::obj(&engine, p1, GRIZZLY_BEARS);
        activate(&mut engine, p0, lancers, 0);
        assert!(
            engine
                .apply(
                    p0,
                    PlayerAction::ChooseTargets {
                        objects: vec![theirs],
                        players: vec![]
                    }
                )
                .is_err()
        );
        aim_at(&mut engine, p0, bear);
        lk::settle(&mut engine);
        assert_eq!(lk::pool_total(&engine, p0), 0);
        if two_shields {
            lk::use_ability(&mut engine, p0, lancers, 0, &[wall], &[]);
        }

        lk::float(&mut engine, p0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut engine, p0, LIGHTNING_BOLT);
        aim_at(&mut engine, p0, source);
        kit::resolve_the_stack(&mut engine, |_, pending| {
            let Pending::ChooseDamageEffect {
                player,
                choice,
                options,
                ..
            } = pending
            else {
                return None;
            };
            assert_eq!(*player, p0);
            Some(PlayerAction::ChooseDamageEffect {
                choice: *choice,
                effect: options[0].id,
            })
        });

        assert_eq!(lk::damage_on(&engine, bear), 1);
        assert_eq!(lk::damage_on(&engine, wall), u16::from(two_shields));
        assert_eq!(lk::damage_on(&engine, source), 2 - u16::from(two_shields));
    }
}

#[test]
fn lancers_en_kor_do_not_redirect_to_a_new_incarnation_of_the_target() {
    let lancers = card_index("ef49dc78-9fd9-4cf8-af10-5a6b8ef7fc57");
    let p0 = lk::P0;
    let mut engine = lk::game(
        SEED,
        &[lancers, GRIZZLY_BEARS],
        &[],
        &[LIGHTNING_BOLT, PLANAR_INCISION],
        &[],
    );
    let source = lk::obj(&engine, p0, lancers);
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    lk::use_ability(&mut engine, p0, lancers, 0, &[bear], &[]);

    lk::float(
        &mut engine,
        p0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 1),
            (ManaColor::Red, 1),
        ],
    );
    lk::cast_at(&mut engine, p0, PLANAR_INCISION, &[bear], &[]);
    lk::cast_at(&mut engine, p0, LIGHTNING_BOLT, &[source], &[]);
    assert_eq!(in_graveyard(&engine, p0, lancers), Some(source));
    assert_eq!(on_battlefield(&engine, p0, GRIZZLY_BEARS), Some(bear));
    assert_eq!(pt(&engine, bear), (3, 3));
    assert_eq!(lk::damage_on(&engine, bear), 0);
}

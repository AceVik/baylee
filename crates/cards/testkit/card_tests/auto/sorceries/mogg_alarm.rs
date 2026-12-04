use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;

#[test]
fn mogg_alarm_sacrifices_two_mountains_you_control_before_creating_goblins() {
    let alarm = card_index("1c2117d5-4600-489c-be5b-dc0ed69b30ca");
    let (p0, p1) = (lk::P0, lk::P1);
    let short = lk::game(SEED, &[mountain(), forest()], &[mountain()], &[alarm], &[]);
    assert!(
        !priority_offer(&short)
            .castable
            .contains(&in_hand(&short, p0, alarm).unwrap())
    );

    let mut engine = lk::game(
        SEED,
        &[mountain(), mountain()],
        &[mountain()],
        &[alarm],
        &[],
    );
    let spell = in_hand(&engine, p0, alarm).unwrap();
    let theirs = lk::obj(&engine, p1, mountain());
    cast_with_floating(&mut engine, p0, alarm);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine
            .apply(p0, PlayerAction::ChooseMode(alternative))
            .unwrap();
    }
    let mut payments = Vec::new();
    for left in [2, 1] {
        let Pending::ChooseCards {
            player,
            options,
            prompt: ChoicePrompt::CostSacrifice,
            ..
        } = engine.pending()
        else {
            panic!("expected a Mountain payment");
        };
        assert_eq!((*player, options.len()), (p0, left));
        assert!(!options.contains(&theirs));
        assert!(payments.iter().all(|id| !options.contains(id)));
        let object = options[0];
        payments.push(object);
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![object],
                },
            )
            .unwrap();
    }
    assert!(engine.state().object(spell).unwrap().alt_cast);
    assert!(payments.iter().all(|&id| {
        engine
            .state()
            .zones
            .contains(id, ZoneLocation::Graveyard(p0))
    }));
    lk::settle(&mut engine);
    let goblins: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            let object = engine.state().object(id).unwrap();
            object.controller == p0 && object.token.is_some()
        })
        .collect();
    assert_eq!(goblins.len(), 2);
    for id in goblins {
        let chars = engine.state().object(id).unwrap().characteristics();
        assert_eq!(pt(&engine, id), (1, 1));
        assert_eq!(chars.colors, ColorSet::from_slice(&[Color::Red]));
        assert!(chars.subtypes.contains(subtypes::creature::GOBLIN));
    }
}

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn includes_blue_in_spent_mana_and_adds_bird_and_flying_to_the_copy() {
    use baylee_core::generated::subtypes::creature::BIRD;
    let card = card_index("b9df2cdf-397c-458d-89cf-911568737ffa");
    let bears = draw_kit::bears();
    for x in [0, 1] {
        let mut e = kit::game_now(SEED, &[llanowar_elves()], &[bears], &[card], &[]);
        let target = kit::obj(&e, P1, bears);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        cast_with_floating(&mut e, P0, card);
        e.apply(P0, PlayerAction::ChooseNumber(x)).unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. }) || stack_is_empty(e)
        });
        let Pending::ChooseTargets {
            options, min: 0, ..
        } = e.pending()
        else {
            panic!("{:?}", e.pending())
        };
        assert_eq!(options.contains(&target), x == 1);
        assert!(options.contains(&kit::obj(&e, P0, llanowar_elves())));
        e.apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: if x == 1 { vec![target] } else { vec![] },
            },
        )
        .unwrap();
        kit::settle(&mut e);
        let id = kit::obj(&e, P0, card);
        assert_eq!(pt(&e, id), if x == 1 { (2, 2) } else { (1, 1) });
        assert!(keywords(&e, id).contains(KeywordSet::FLYING));
        assert!(
            e.state()
                .object(id)
                .unwrap()
                .characteristics()
                .subtypes
                .contains(BIRD)
        );
    }
}

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn ramosian_rally_uses_a_creatures_tap_as_its_alternative_cost_with_your_plains() {
    let rally = card_index("2731c237-eda1-4b74-a294-502d574f4435");
    let bear = grizzly_bears();
    let p0 = lk::P0;
    let p1 = lk::P1;
    let without_plains = lk::game(SEED, &[forest(), bear], &[plains(), bear], &[rally], &[]);
    let ineligible = in_hand(&without_plains, p0, rally).unwrap();
    assert!(
        !priority_offer(&without_plains)
            .castable
            .contains(&ineligible)
    );

    let mut no_untapped_creature = lk::game(
        SEED,
        &[plains(), llanowar_elves()],
        &[plains(), bear],
        &[rally],
        &[],
    );
    tap_all_mana(&mut no_untapped_creature, p0);
    let ineligible = in_hand(&no_untapped_creature, p0, rally).unwrap();
    assert!(
        !priority_offer(&no_untapped_creature)
            .castable
            .contains(&ineligible)
    );

    let mut engine = lk::game(SEED, &[plains()], &[plains(), bear], &[bear, rally], &[]);
    lk::float(&mut engine, p0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, p0, bear);
    lk::settle(&mut engine);
    assert_eq!(lk::pool_total(&engine, p0), 0);
    let spell = in_hand(&engine, p0, rally).unwrap();
    let land = lk::obj(&engine, p0, plains());
    let ours = lk::obj(&engine, p0, bear);
    let theirs = lk::obj(&engine, p1, bear);

    cast_with_floating(&mut engine, p0, rally);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine
            .apply(p0, PlayerAction::ChooseMode(alternative))
            .unwrap();
    }
    let Pending::ChooseCards {
        player,
        options,
        prompt: ChoicePrompt::CostTap,
        ..
    } = engine.pending()
    else {
        panic!("expected a creature to tap");
    };
    assert_eq!((*player, options.as_slice()), (p0, &[ours][..]));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ours],
            },
        )
        .unwrap();
    assert!(is_tapped(&engine, ours));
    assert!(!is_tapped(&engine, theirs));
    assert!(!is_tapped(&engine, land));
    assert!(engine.state().object(spell).unwrap().alt_cast);
    assert_eq!(engine.state().object(spell).unwrap().zone, Zone::Stack);
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, ours), (3, 3));
    assert_eq!(pt(&engine, theirs), (2, 2));
}

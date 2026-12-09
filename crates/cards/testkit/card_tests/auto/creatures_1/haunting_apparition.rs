use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{
    CRAW_WURM, FOG, GRIZZLY_BEARS, MERFOLK_OF_THE_PEARL_TRIDENT, PYROCLASM, TERROR,
};

#[test]
fn haunting_apparition_counts_green_creature_cards_only_in_the_chosen_graveyard() {
    let (owner, chosen, other) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let apparition = card_index("ced9130c-2865-49df-abdd-84069aa1b180");
    let mut engine = Duel::table(SEED, forest(), 3)
        .hand(0, &[apparition, PYROCLASM, TERROR])
        .hand(1, &[FOG])
        .battlefield(0, &[GRIZZLY_BEARS])
        .battlefield(
            1,
            &[
                forest(),
                GRIZZLY_BEARS,
                CRAW_WURM,
                MERFOLK_OF_THE_PEARL_TRIDENT,
            ],
        )
        .battlefield(2, &[GRIZZLY_BEARS])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, owner);
    lk::float(&mut engine, owner, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, owner, PYROCLASM);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == chosen),
    );
    cast_from_hand(&mut engine, chosen, FOG);
    pass_until(&mut engine, |e| at_rest(e, owner));

    assert_eq!(
        pt(&engine, in_hand(&engine, owner, apparition).unwrap()),
        (1, 2)
    );
    lk::float(
        &mut engine,
        owner,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    cast_with_floating(&mut engine, owner, apparition);
    assert_eq!(pt(&engine, on_stack(&engine, apparition).unwrap()), (1, 2));
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    let Pending::ChoosePlayer { player, options } = engine.pending() else {
        unreachable!();
    };
    assert_eq!(*player, owner);
    assert_eq!(options, &[chosen, other]);
    engine
        .apply(owner, PlayerAction::ChoosePlayer(chosen))
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, owner));

    let creature = on_battlefield(&engine, owner, apparition).unwrap();
    assert_eq!(pt(&engine, creature), (2, 2));
    let wurm = on_battlefield(&engine, chosen, CRAW_WURM).unwrap();
    lk::float(&mut engine, owner, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, owner, TERROR);
    aim_at(&mut engine, owner, wurm);
    pass_until(&mut engine, |e| at_rest(e, owner));
    assert_eq!(pt(&engine, creature), (3, 2));

    engine.apply(chosen, PlayerAction::Concede).unwrap();
    assert_eq!(on_battlefield(&engine, owner, apparition), Some(creature));
    assert_eq!(pt(&engine, creature), (1, 2));
}

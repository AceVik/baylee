//! Tests for `Declaration of Naught` (`55c71732-6ba1-401d-8759-4d64dae22133`).
use super::*;

fn declaration_of_naught() -> CardIndex {
    card_index("55c71732-6ba1-401d-8759-4d64dae22133")
}

#[test]
fn declaration_of_naught_counters_only_the_named_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(517, island())
        .battlefield(0, &[island(), island(), island()])
        .battlefield(1, &[mountain(), forest(), forest()])
        .hand(0, &[declaration_of_naught()])
        .hand(1, &[shock(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lands = all_on_battlefield(&engine, p0, island());
    for id in &lands[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, declaration_of_naught());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseCardName {
                card: shock(),
                face: 0,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Advance to P1's main phase keeping Mountain untapped for Shock.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana_but(&mut engine, p1, Some(mountain()));
    cast_with_floating(&mut engine, p1, grizzly_bears());
    // Differently named spell cannot be targeted when activating Declaration.
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());

    // Now P1 casts the named Shock; P0 counters it.
    cast_from_hand(&mut engine, p1, shock());
    w5_aim_player(&mut engine, p1, p0);
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: lands[2] })
        .unwrap();
    activate(&mut engine, p0, declaration_of_naught(), 0);
    let spell = on_stack(&engine, p1, shock()).unwrap();
    aim_at(&mut engine, p0, spell);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 20);
    assert!(in_graveyard(&engine, p1, shock()).is_some());
}

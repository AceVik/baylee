use super::*;
use baylee_core::generated::index;

#[test]
fn abeyance_locks_only_the_named_players_spells_and_nonmana_abilities_this_turn() {
    let (caster, target, other) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let abeyance = card_index("6300de53-6e71-4f0e-87e1-b0acd25c59a8");
    let mut engine = Duel::table(SEED, island(), 3)
        .hand(0, &[abeyance])
        .hand(1, &[brainstorm(), index::PONDER, grizzly_bears()])
        .hand(2, &[brainstorm()])
        .battlefield(0, &[plains(), plains()])
        .battlefield(
            1,
            &[
                island(),
                island(),
                forest(),
                index::LLANOWAR_ELVES,
                index::PRODIGAL_SORCERER,
            ],
        )
        .battlefield(2, &[island(), index::PRODIGAL_SORCERER])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, target);

    let instant = in_hand(&engine, target, brainstorm()).unwrap();
    let sorcery = in_hand(&engine, target, index::PONDER).unwrap();
    let creature = in_hand(&engine, target, grizzly_bears()).unwrap();
    let elf = on_battlefield(&engine, target, index::LLANOWAR_ELVES).unwrap();
    let wizard = on_battlefield(&engine, target, index::PRODIGAL_SORCERER).unwrap();
    tap_all_mana_but(&mut engine, target, Some(index::LLANOWAR_ELVES));
    let legal = priority_offer(&engine);
    assert!(legal.castable.contains(&instant));
    assert!(legal.castable.contains(&sorcery));
    assert!(legal.castable.contains(&creature));
    assert!(legal.abilities.contains(&(wizard, 0)));
    assert!(legal.abilities.contains(&(elf, 0)));

    let library_before = library_size(&engine, caster);
    pass_until(&mut engine, |e| at_rest(e, caster));
    cast_from_hand(&mut engine, caster, abeyance);
    engine
        .apply(caster, PlayerAction::ChoosePlayer(target))
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, target));

    let legal = priority_offer(&engine);
    assert!(!legal.castable.contains(&instant));
    assert!(!legal.castable.contains(&sorcery));
    assert!(legal.castable.contains(&creature));
    assert!(!legal.abilities.contains(&(wizard, 0)));
    assert_eq!(library_size(&engine, caster), library_before - 1);
    engine
        .apply(
            target,
            PlayerAction::ActivateAbility {
                source: elf,
                ability_index: 0,
            },
        )
        .expect("a mana ability remains legal");

    pass_until(&mut engine, |e| at_rest(e, other));
    tap_all_mana(&mut engine, other);
    let other_instant = in_hand(&engine, other, brainstorm()).unwrap();
    let other_wizard = on_battlefield(&engine, other, index::PRODIGAL_SORCERER).unwrap();
    let legal = priority_offer(&engine);
    assert!(legal.castable.contains(&other_instant));
    assert!(legal.abilities.contains(&(other_wizard, 0)));

    reach_their_main_phase(&mut engine, caster);
    reach_their_main_phase(&mut engine, target);
    tap_all_mana_but(&mut engine, target, Some(index::LLANOWAR_ELVES));
    let legal = priority_offer(&engine);
    assert!(legal.castable.contains(&instant));
    assert!(legal.castable.contains(&sorcery));
    assert!(legal.abilities.contains(&(wizard, 0)));
}

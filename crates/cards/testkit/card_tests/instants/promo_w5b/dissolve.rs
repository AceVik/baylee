//! `Dissolve` — `{1}{U}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dissolve() -> CardIndex {
    card_index("2f0741f9-802b-4761-8094-7b1f3ea1a424")
}

/// Oracle: "Counter target spell. Scry 1."
#[test]
fn dissolve_counters_target_spell_and_scries_one_to_bottom() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[dissolve()])
        .hand(1, &[index::GRIZZLY_BEARS])
        .battlefield(0, &[island(), island(), island()])
        .battlefield(1, &[forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let top = *partials_w1b_kit::library_of(&engine, p0).last().unwrap();
    cast_from_hand(&mut engine, p1, index::GRIZZLY_BEARS);
    let spell = on_stack(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    partials_w1b_kit::let_the_engine_step(&mut engine);
    cast_from_hand(&mut engine, p0, dissolve());
    aim_at(&mut engine, p0, spell);

    let mut scried = false;
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::Arrange {
            player,
            cards,
            piles,
            prompt,
        } => {
            assert_eq!(*player, p0);
            assert_eq!(*prompt, baylee_engine::choice::ArrangePrompt::Scry);
            assert_eq!(*cards, vec![top]);
            assert_eq!(*piles, scry_piles(1));
            scried = true;
            Some(look_answer(cards, &[top]))
        }
        _ => None,
    });

    assert!(scried);
    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none());
    assert_eq!(
        partials_w1b_kit::library_of(&engine, p0).first().copied(),
        Some(top)
    );
}

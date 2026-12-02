//! `cards/artifacts/.../alhammarret_s_archive.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn alhammarret_s_archive() -> CardIndex {
    card_index("d5c4d36c-54b3-4149-906b-a57a670260fc")
}

fn divination() -> CardIndex {
    card_index("273b339c-964b-4a18-8eb5-ceb8abcdfd9e")
}

fn scroll_of_avacyn() -> CardIndex {
    card_index("f728c4f1-178f-421b-a713-21f85892f051")
}

/// Doubles your life gain and extra draws while leaving the first card of your
/// draw step as a single draw.
#[test]
fn alhammarret_s_archive_doubles_life_gain_and_extra_draws_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                alhammarret_s_archive(),
                serra_angel(),
                island(),
                island(),
                island(),
                plains(),
            ],
        )
        .hand(0, &[divination(), scroll_of_avacyn()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Scroll of Avacyn ({1}) on Turn 1.
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, scroll_of_avacyn());
    pass_until(&mut engine, stack_is_empty);

    // Cycle back to p0's next turn: draw-step first card stays a single draw.
    let _ = walk_to_own_main(&mut engine, p1);
    let lib_before_draw_step = library_size(&engine, p0);
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(library_size(&engine, p0), lib_before_draw_step - 1);

    // Cast Divination ("Draw 2"): Archive doubles each draw -> 4 cards drawn.
    let three_islands: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == island()))
        })
        .take(3)
        .collect();
    tap_mana_where(&mut engine, p0, |id| three_islands.contains(&id));
    let lib_before_div = library_size(&engine, p0);
    cast_with_floating(&mut engine, p0, divination());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before_div - 4);

    // Crack Scroll of Avacyn ({1}, Sac) with Serra Angel: 1 -> 2 drawn and 5 -> 10 life gained.
    tap_all_mana(&mut engine, p0);
    let lib_before_sac = library_size(&engine, p0);
    activate(&mut engine, p0, scroll_of_avacyn(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before_sac - 2);
    assert_eq!(engine.state().players[0].life, 30);
}

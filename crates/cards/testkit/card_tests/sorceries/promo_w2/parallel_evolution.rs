//! `Parallel Evolution` (`TOR`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn parallel_evolution() -> CardIndex {
    card_index("963cfdbe-775c-4267-a617-66f10e9d7f4f")
}

/// `Parallel Evolution` doubles creature tokens for each token's controller
/// (ignoring nontoken creatures), and its Flashback `{4}{G}{G}{G}` doubles
/// them again and exiles itself.
#[test]
fn parallel_evolution_doubles_each_players_creature_tokens_and_flashes_back() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[forest()])
        .hand(0, &[index::CHATTER_OF_THE_SQUIRREL, parallel_evolution()])
        .hand(1, &[index::CHATTER_OF_THE_SQUIRREL])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // P0 creates 1 Squirrel token on turn 1.
    let p0_lands = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| id == p0_lands[0]);
    cast_with_floating(&mut engine, p0, index::CHATTER_OF_THE_SQUIRREL);
    pass_until(&mut engine, |e| at_rest(e, p0));
    assert_eq!(tokens_of(&engine, p0).len(), 1);

    // P1 creates 1 Squirrel token on P1's turn 1.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, index::CHATTER_OF_THE_SQUIRREL);
    pass_until(&mut engine, |e| at_rest(e, p1));
    assert_eq!(tokens_of(&engine, p1).len(), 1);

    // Back on P0's main phase: cast Parallel Evolution ({3}{G}{G}).
    reach_their_main_phase(&mut engine, p0);
    let p0_lands = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| p0_lands[..5].contains(&id));
    cast_with_floating(&mut engine, p0, parallel_evolution());
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(tokens_of(&engine, p0).len(), 2, "P0 doubled 1 -> 2 tokens");
    assert_eq!(tokens_of(&engine, p1).len(), 2, "P1 doubled 1 -> 2 tokens");
    assert_eq!(
        all_on_battlefield(&engine, p0, index::GRIZZLY_BEARS).len(),
        1,
        "nontoken creature is not copied"
    );

    // Flashback {4}{G}{G}{G}: doubles 2 -> 4 for each player and exiles itself.
    let evo = in_graveyard(&engine, p0, parallel_evolution()).unwrap();
    tap_mana_where(&mut engine, p0, |id| p0_lands[5..12].contains(&id));
    engine
        .apply(p0, PlayerAction::CastSpell { card: evo })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(tokens_of(&engine, p0).len(), 4);
    assert_eq!(tokens_of(&engine, p1).len(), 4);
    assert_eq!(engine.state().object(evo).unwrap().zone, Zone::Exile);
}

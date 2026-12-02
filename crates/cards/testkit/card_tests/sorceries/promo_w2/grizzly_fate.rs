//! `Grizzly Fate` (`JUD`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{color::Color, generated::subtypes};

fn grizzly_fate() -> CardIndex {
    card_index("f3073e4f-ca7e-4fde-88a4-bd7b6ebfbc8c")
}

/// `Grizzly Fate` creates two 2/2 green Bear tokens below threshold (6 cards
/// in graveyard) and four Bear tokens at threshold (7+ cards in graveyard
/// during resolution), including when cast via Flashback `{5}{G}{G}` (which
/// exiles it afterward).
#[test]
fn grizzly_fate_scales_with_threshold_and_flashes_back() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 12])
        .hand(0, &[grizzly_fate()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 6 cards in graveyard -> below threshold -> 2 Bear tokens.
    seed_graveyard(&mut engine, p0, 6);
    let lands = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| lands[..5].contains(&id));
    cast_with_floating(&mut engine, p0, grizzly_fate());
    pass_until(&mut engine, |e| at_rest(e, p0));

    let bears_before = tokens_of(&engine, p0);
    assert_eq!(bears_before.len(), 2, "6 cards in graveyard gives 2 Bears");
    for bear in &bears_before {
        let obj = engine.state().object(*bear).unwrap();
        assert_eq!(pt(&engine, *bear), (2, 2));
        assert!(obj.characteristics().colors.contains(Color::Green));
        assert!(
            obj.characteristics()
                .subtypes
                .contains(subtypes::creature::BEAR)
        );
    }

    // Add one more card to graveyard (8 total including Grizzly Fate itself) so
    // 7 cards remain in graveyard while Flashback resolves -> 4 more Bears.
    seed_graveyard(&mut engine, p0, 1);
    let fate = in_graveyard(&engine, p0, grizzly_fate()).unwrap();
    tap_mana_where(&mut engine, p0, |id| lands[5..12].contains(&id));
    engine
        .apply(p0, PlayerAction::CastSpell { card: fate })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    assert_eq!(
        engine.state().players[0].mana_pool.total(),
        0,
        "Flashback costs {{5}}{{G}}{{G}}"
    );
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        tokens_of(&engine, p0).len(),
        6,
        "2 initial + 4 threshold Bears"
    );
    assert_eq!(
        engine.state().object(fate).unwrap().zone,
        Zone::Exile,
        "Flashback exiles Grizzly Fate"
    );
}

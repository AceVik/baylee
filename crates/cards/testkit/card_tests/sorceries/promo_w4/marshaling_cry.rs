//! `cards/sorceries/promo_w4/marshaling_cry.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "0dc30c06-3900-44e8-9e63-c232e42c1b5c"
fn marshaling_cry() -> CardIndex {
    card_index("0dc30c06-3900-44e8-9e63-c232e42c1b5c")
}

/// `Marshaling Cry` (`{1}{W}{W}`, Cycling `{2}`, Flashback `{3}{W}`): cycles
/// from hand into the graveyard to draw a card, then flashes back from the
/// graveyard to give your creatures `+1/+1` and vigilance until end of turn
/// before exiling itself.
#[test]
fn marshaling_cry_cycles_into_graveyard_and_flashes_back_for_pump_and_vigilance() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[marshaling_cry()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = all_on_battlefield(&engine, p0, plains());
    let my_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let their_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let lib_before = library_size(&engine, p0);

    // 1. Cycle for {2}: discards Marshaling Cry and draws a card.
    tap_mana_where(&mut engine, p0, |id| p0_plains[..2].contains(&id));
    activate(&mut engine, p0, marshaling_cry(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    let buried = in_graveyard(&engine, p0, marshaling_cry()).unwrap();

    // 2. Flashback for {3}{W}: pumps only your creatures +1/+1 + vigilance and exiles.
    tap_mana_where(&mut engine, p0, |id| p0_plains[2..6].contains(&id));
    engine
        .apply(p0, PlayerAction::CastSpell { card: buried })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, my_bears), (3, 3));
    assert!(keywords(&engine, my_bears).contains(KeywordSet::VIGILANCE));
    assert_eq!(pt(&engine, their_bears), (2, 2));
    assert!(!keywords(&engine, their_bears).contains(KeywordSet::VIGILANCE));
    assert_eq!(engine.state().object(buried).unwrap().zone, Zone::Exile);

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, my_bears), (2, 2));
    assert!(!keywords(&engine, my_bears).contains(KeywordSet::VIGILANCE));
}

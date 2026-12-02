#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_engine::event::GameEvent;

fn sorcerer_s_strongbox() -> CardIndex {
    card_index("c4f58768-35b2-4e17-9129-c9e39b8ed339")
}

fn flip_result(engine: &Engine<RegistryLookup>) -> bool {
    engine
        .state()
        .journal
        .entries()
        .iter()
        .rev()
        .find_map(|e| match e.event {
            GameEvent::CoinFlipped { won, .. } => Some(won),
            _ => None,
        })
        .expect("coin flip recorded")
}

#[test]
fn sorcerers_strongbox_sacrifices_and_draws_three_on_win_and_keeps_on_loss() {
    let p0 = PlayerId::new(0);
    let mut saw_win = false;
    let mut saw_loss = false;

    for seed in 0..32_u64 {
        let mut engine = Duel::new(seed, forest())
            .battlefield(0, &[sorcerer_s_strongbox(), forest(), forest()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);

        let box_id = on_battlefield(&engine, p0, sorcerer_s_strongbox()).unwrap();
        let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

        tap_all_mana(&mut engine, p0);
        activate(&mut engine, p0, sorcerer_s_strongbox(), 0);
        pass_until(&mut engine, stack_is_empty);

        if flip_result(&engine) {
            saw_win = true;
            assert!(on_battlefield(&engine, p0, sorcerer_s_strongbox()).is_none());
            assert!(in_graveyard(&engine, p0, sorcerer_s_strongbox()).is_some());
            assert_eq!(
                engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
                hand_before + 3
            );
        } else {
            saw_loss = true;
            assert_eq!(
                on_battlefield(&engine, p0, sorcerer_s_strongbox()),
                Some(box_id)
            );
            assert!(is_tapped(&engine, box_id));
            assert_eq!(
                engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
                hand_before
            );
        }
        if saw_win && saw_loss {
            break;
        }
    }

    assert!(
        saw_win && saw_loss,
        "observed both win and loss coin-flip outcomes"
    );
}

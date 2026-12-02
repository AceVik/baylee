//! `cards/2002/src/ons/future_sight.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn future_sight() -> CardIndex {
    card_index("93a0e938-b916-47ec-9803-369e885e253c")
}

/// `Future Sight` ({2}{U}{U}{U}, Enchantment):
/// Top library card stays revealed to all (yours only), and you may play lands
/// and cast spells from the top of your library.
#[test]
fn future_sight_reveals_your_top_card_and_allows_playing_and_casting_from_top() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[future_sight(), forest(), forest()])
        .hand(0, &[grizzly_bears(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    assert!(engine.state().library_top_revealed(p0));
    assert!(!engine.state().library_top_revealed(p1));

    // Put Grizzly Bears first then Mountain on top so Mountain is top, Bears underneath.
    let top_bears = hand_to_library_top(&mut engine, p0, grizzly_bears());
    let top_mountain = hand_to_library_top(&mut engine, p0, mountain());
    engine.refresh_offer();

    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(legal.lands.contains(&top_mountain));
    assert!(!legal.castable_once_paid(top_bears), "Bears is beneath top");

    // Play Mountain off top of library -> Grizzly Bears becomes new top and is castable!
    engine
        .apply(p0, PlayerAction::PlayLand { card: top_mountain })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, mountain()).is_some());

    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert!(legal.castable_once_paid(top_bears));

    tap_all_mana(&mut engine, p0);
    engine
        .apply(p0, PlayerAction::CastSpell { card: top_bears })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
}

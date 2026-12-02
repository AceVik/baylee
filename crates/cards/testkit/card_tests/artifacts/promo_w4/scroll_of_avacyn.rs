//! `cards/artifacts/.../scroll_of_avacyn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn scroll_of_avacyn() -> CardIndex {
    card_index("f728c4f1-178f-421b-a713-21f85892f051")
}

/// `{1}`, Sacrifice draws a card and gains 5 life only if you control an Angel.
#[test]
fn scroll_of_avacyn_draws_and_gains_five_life_only_with_your_angel() {
    let p0 = PlayerId::new(0);

    // Without controlling an Angel (even though p1 controls Serra Angel): draw 1, gain 0 life.
    let mut without_angel = Duel::new(SEED, plains())
        .battlefield(0, &[scroll_of_avacyn(), plains()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut without_angel);
    reach_main_phase(&mut without_angel, p0);

    let scroll = on_battlefield(&without_angel, p0, scroll_of_avacyn()).expect("Scroll on board");
    let hand_before = without_angel
        .state()
        .zones
        .list(ZoneLocation::Hand(p0))
        .len();
    tap_all_mana(&mut without_angel, p0);
    activate(&mut without_angel, p0, scroll_of_avacyn(), 0);
    pass_until(&mut without_angel, stack_is_empty);

    assert_eq!(
        without_angel.state().object(scroll).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(
        without_angel
            .state()
            .zones
            .list(ZoneLocation::Hand(p0))
            .len(),
        hand_before + 1
    );
    assert_eq!(without_angel.state().players[0].life, 20);

    // Controlling your own Angel gains 5 life alongside drawing a card.
    let mut with_angel = Duel::new(SEED, plains())
        .battlefield(0, &[scroll_of_avacyn(), serra_angel(), plains()])
        .start();
    keep_mulligans(&mut with_angel);
    reach_main_phase(&mut with_angel, p0);

    let hand_before_angel = with_angel.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut with_angel, p0);
    activate(&mut with_angel, p0, scroll_of_avacyn(), 0);
    pass_until(&mut with_angel, stack_is_empty);

    assert_eq!(
        with_angel.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_angel + 1
    );
    assert_eq!(with_angel.state().players[0].life, 25);
}

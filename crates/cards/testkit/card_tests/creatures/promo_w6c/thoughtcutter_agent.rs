//! `cards/sets/2008/src/ala/thoughtcutter_agent.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::GameEvent;

fn thoughtcutter_agent() -> CardIndex {
    card_index("06ada754-da78-4eda-8be7-3ac4f06115c4")
}

#[test]
fn thoughtcutter_agent_drains_one_life_and_reveals_target_players_hand() {
    let mut e = lk::game(
        SEED,
        &[thoughtcutter_agent()],
        &[],
        &[],
        &[plains(), island()],
    );
    let agent = lk::obj(&e, lk::P0, thoughtcutter_agent());
    let hand_cards = e.state().zones.list(ZoneLocation::Hand(lk::P1)).to_vec();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Black, 1)],
    );
    lk::use_ability(&mut e, lk::P0, thoughtcutter_agent(), 0, &[], &[lk::P1]);

    assert!(lk::tapped(&e, agent));
    assert_eq!(lk::life(&e, lk::P1), 19);
    assert!(e.journal().entries().iter().any(|ev| {
        matches!(
            &ev.event,
            GameEvent::Revealed { player, cards } if *player == lk::P1 && *cards == hand_cards
        )
    }));
}

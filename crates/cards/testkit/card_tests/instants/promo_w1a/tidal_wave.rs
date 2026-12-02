//! `cards/sets/1996/src/mir/tidal_wave.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "c5f5b7e5-af1e-4c8a-8d44-3e2152955d4e"
fn tidal_wave() -> CardIndex {
    card_index("c5f5b7e5-af1e-4c8a-8d44-3e2152955d4e")
}

/// `Tidal Wave` ({2}{U}): creates a 5/5 blue Wall creature token with defender
/// and sacrifices it at the beginning of the next end step.
#[test]
fn tidal_wave_creates_wall_token_and_sacrifices_it_at_end_step() {
    let mut engine = lk::game(SEED, &[], &[], &[tidal_wave()], &[]);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    lk::cast_at(&mut engine, P0, tidal_wave(), &[], &[]);

    let tokens = tokens_of(&engine, P0);
    assert_eq!(tokens.len(), 1, "created one Wall token");
    let wall = tokens[0];
    assert_eq!(pt(&engine, wall), (5, 5));
    assert!(keywords(&engine, wall).contains(KeywordSet::DEFENDER));
    let chars = engine.state().object(wall).unwrap().characteristics();
    assert_eq!(chars.colors, ColorSet::of(Color::Blue));
    assert!(chars.subtypes.contains(subtypes::creature::WALL));

    reach_their_main_phase(&mut engine, P1);
    assert!(
        tokens_of(&engine, P0).is_empty(),
        "Wall token left the battlefield at the next end step"
    );
    assert!(
        engine.state().journal.entries().iter().any(|e| matches!(
            e.event,
            GameEvent::ZoneChanged {
                object,
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                ..
            } if object == wall
        )),
        "Wall token was sacrificed to the graveyard at the end step"
    );
}

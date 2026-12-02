//! `crates/cards/sets/2007/src/lrw/boggart_forager.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn boggart_forager() -> CardIndex {
    card_index("cef9e0d3-5e28-4c5f-88fc-0d78af5a4db1")
}

#[test]
fn boggart_forager_sacrifices_to_shuffle_target_players_library() {
    let (mut e, p0, p1) =
        cr_start(Duel::new(SEED, mountain()).battlefield(0, &[boggart_forager()]));
    let forager = on_battlefield(&e, p0, boggart_forager()).expect("Forager");
    let before_count = e
        .journal()
        .entries()
        .iter()
        .filter(|entry| {
            matches!(
                entry.event,
                baylee_engine::event::GameEvent::Shuffled { player, .. } if player == p1
            )
        })
        .count();

    float_all_mana(&mut e, p0, 1);
    activate(&mut e, p0, boggart_forager(), 0);
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(forager).expect("sacrificed").zone,
        Zone::Graveyard
    );
    let after_count = e
        .journal()
        .entries()
        .iter()
        .filter(|entry| {
            matches!(
                entry.event,
                baylee_engine::event::GameEvent::Shuffled { player, .. } if player == p1
            )
        })
        .count();
    assert_eq!(after_count, before_count + 1);
}

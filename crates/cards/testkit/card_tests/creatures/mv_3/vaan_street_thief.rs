use super::*;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::{event::Cause, zone::ZonePosition};
use legends_kit::{self as lk, P0, P1};

#[test]
fn an_empty_library_still_leaves_a_treasure() {
    let card = card_index("24fd1f47-bb15-45c6-a7b1-ba8eb3bb8b1d");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let scout = lk::obj(&e, P0, card);
        let state = e.dev_state_mut(P0).unwrap();
        for id in state.zones.list(ZoneLocation::Library(P1)).clone() {
            state
                .move_object(
                    id,
                    ZoneLocation::Graveyard(P1),
                    ZonePosition::Top,
                    Cause::Setup,
                )
                .unwrap();
        }
        e.refresh_offer();
        lk::attack(&mut e, &[scout]);
        lk::through_combat(&mut e);
        let treasures = lk::token_names(&e, P0)
            .into_iter()
            .filter(|name| name == "Treasure")
            .count();
        assert_eq!(treasures, usize::from(revision >= 9));
    }
}

#[test]
fn the_stolen_spell_grows_the_scout_instead_of_making_treasure() {
    use baylee_core::generated::index;
    let card = index::VAAN_STREET_THIEF;
    let mut e = lk::game_now(SEED, &[card], &[], &[], &[index::ORNITHOPTER]);
    let scout = lk::obj(&e, P0, card);
    let stolen = lk::put_on_top(&mut e, P1, index::ORNITHOPTER);
    lk::attack(&mut e, &[scout]);
    lk::block(&mut e, &[]);
    assert_eq!(lk::card_choice(&mut e), (P0, vec![stolen]));
    lk::choose(&mut e, &[stolen]);
    lk::through_combat(&mut e);
    assert_eq!(lk::obj(&e, P0, index::ORNITHOPTER), stolen);
    assert_eq!(counters_on(&e, scout, CounterKind::P1P1), 1);
    assert!(
        !lk::token_names(&e, P0)
            .iter()
            .any(|name| name == "Treasure")
    );
}

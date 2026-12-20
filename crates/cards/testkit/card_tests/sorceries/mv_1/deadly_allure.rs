//! `sorceries/mv_1/deadly_allure.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn deadly_allure() -> CardIndex {
    card_index("f9cdaecd-9621-4a9a-888e-748ecfe551fd")
}

/// "Target creature gains deathtouch until end of turn and must be blocked
/// this turn if able. Flashback {G}": cast for {B}, then from the graveyard
/// for {G}, after which it is exiled.
#[test]
fn deadly_allure_forces_a_deadly_block_and_comes_back_once() {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE, index::WALL_OF_WOOD],
        &[deadly_allure()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let stone = lk::obj(&e, P1, index::WALL_OF_STONE);
    let wood = lk::obj(&e, P1, index::WALL_OF_WOOD);
    lk::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut e, P0, deadly_allure(), &[bears], &[]);
    assert!(keywords(&e, bears).contains(KeywordSet::DEATHTOUCH));
    assert!(!keywords(&e, giant).contains(KeywordSet::DEATHTOUCH));

    let card = in_graveyard(&e, P0, deadly_allure()).expect("it resolved");
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        e.apply(P0, PlayerAction::ChooseMode(0)).unwrap();
    }
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, card), Zone::Exile);
    assert!(keywords(&e, giant).contains(KeywordSet::DEATHTOUCH));

    lk::attack(&mut e, &[bears, giant]);
    assert!(
        e.apply(
            P1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(stone, bears)]
            }
        )
        .is_err(),
        "each of the two must be blocked"
    );
    lk::block(&mut e, &[(stone, bears), (wood, giant)]);
    lk::through_combat(&mut e);
    for wall in [stone, wood] {
        assert_eq!(lk::zone_of(&e, wall), Zone::Graveyard, "deathtouch");
    }
}
